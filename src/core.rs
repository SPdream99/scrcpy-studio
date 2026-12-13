use std::collections::HashSet;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// CREATE_NO_WINDOW — keeps spawned scrcpy/adb free of a console window.
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[cfg(windows)]
fn hide_console(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_console(_cmd: &mut Command) {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CoreSource {
    Installed,
    SystemPath,
    Custom,
}

#[derive(Clone, Debug)]
pub struct CoreInfo {
    pub exe: PathBuf,
    pub version: String,
    pub source: CoreSource,
}

impl CoreInfo {
    pub fn dir(&self) -> PathBuf {
        self.exe.parent().map(|p| p.to_path_buf()).unwrap_or_default()
    }
    pub fn name(&self) -> String {
        format!("scrcpy {}", self.version)
    }
}

#[derive(Clone, Debug)]
pub struct Release {
    pub version: String,
    pub asset_name: String,
    pub asset_url: String,
    pub size: u64,
    pub sums_url: Option<String>,
}

/// Scan the install root, the configured core and PATH for scrcpy.exe, newest first.
pub fn discover(active: &str, core_dir: &str) -> Vec<CoreInfo> {
    let mut out: Vec<CoreInfo> = Vec::new();
    let mut keys: HashSet<String> = HashSet::new();

    let mut add = |exe: PathBuf, source: CoreSource| {
        if !exe.is_file() {
            return;
        }
        if !keys.insert(path_key(&exe)) {
            return;
        }
        let version = version_of(&exe).unwrap_or_default();
        out.push(CoreInfo { exe, version, source });
    };

    let root = core_dir.trim();
    let root_path = PathBuf::from(root);
    if !root.is_empty() && root_path.is_dir() {
        add(root_path.join("scrcpy.exe"), CoreSource::Installed);
        if let Ok(rd) = fs::read_dir(&root_path) {
            let mut dirs: Vec<PathBuf> = rd
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .collect();
            dirs.sort();
            for d in dirs {
                add(d.join("scrcpy.exe"), CoreSource::Installed);
            }
        }
    }

    let active = active.trim();
    if !active.is_empty() {
        let p = PathBuf::from(active);
        let in_root = !root.is_empty() && inside(&p, &root_path);
        let source = if in_root { CoreSource::Installed } else { CoreSource::Custom };
        add(p, source);
    }

    if let Ok(path_env) = std::env::var("PATH") {
        for dir in path_env.split(';') {
            let dir = dir.trim().trim_matches('"');
            if dir.is_empty() {
                continue;
            }
            add(PathBuf::from(dir).join("scrcpy.exe"), CoreSource::SystemPath);
        }
    }

    out.sort_by(|a, b| version_key(&b.version).cmp(&version_key(&a.version)));
    out
}

/// `scrcpy --version` -> "5.0.1"
pub fn version_of(exe: &Path) -> Option<String> {
    let mut cmd = Command::new(exe);
    cmd.arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    hide_console(&mut cmd);
    let out = cmd.output().ok()?;
    let mut text = String::from_utf8_lossy(&out.stdout).to_string();
    if !text.contains("scrcpy") {
        text.push('\n');
        text.push_str(&String::from_utf8_lossy(&out.stderr));
    }
    parse_version_line(&text)
}

/// First line of the form `scrcpy 5.0.1 <https://...>` -> "5.0.1".
fn parse_version_line(text: &str) -> Option<String> {
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut it = line.split_whitespace();
        let Some(first) = it.next() else { continue };
        if !first.eq_ignore_ascii_case("scrcpy") {
            continue;
        }
        let Some(tok) = it.next() else { continue };
        let ver = tok
            .trim_matches(|c: char| !(c.is_ascii_digit() || c == '.'))
            .trim_matches('.');
        if ver.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) {
            return Some(ver.to_string());
        }
    }
    None
}

/// Numeric semver sort key; non-numeric parts count as 0.
fn version_key(v: &str) -> Vec<u64> {
    let mut key: Vec<u64> = v
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<u64>().unwrap_or(0))
        .collect();
    while key.len() < 3 {
        key.push(0);
    }
    key
}

fn path_key(p: &Path) -> String {
    let real = fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    real.to_string_lossy().to_lowercase()
}

fn inside(p: &Path, root: &Path) -> bool {
    let p = fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let r = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    p.to_string_lossy()
        .to_lowercase()
        .starts_with(&r.to_string_lossy().to_lowercase())
}

fn with_mirror(mirror: &str, url: &str) -> String {
    let m = mirror.trim();
    if m.is_empty() || url.starts_with(m) {
        return url.to_string();
    }
    if m.ends_with('/') {
        format!("{m}{url}")
    } else {
        format!("{m}/{url}")
    }
}

/// GitHub releases/latest, choosing the win64 asset (winarm64 on ARM machines).
pub fn fetch_latest(repo: &str, mirror: &str) -> Result<Release, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(20))
        .build();
    let url = format!(
        "https://api.github.com/repos/{}/releases/latest",
        repo.trim().trim_matches('/')
    );
    let resp = agent
        .get(&url)
        .set("User-Agent", "ScrcpyStudio")
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("Không lấy được bản mới nhất từ GitHub: {e}"))?;
    let body = resp
        .into_string()
        .map_err(|e| format!("Không đọc được phản hồi GitHub: {e}"))?;
    let json: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| format!("JSON GitHub không hợp lệ: {e}"))?;

    let tag = json
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if tag.is_empty() {
        return Err("Bản phát hành không có tag_name.".to_string());
    }

    let want = if std::env::consts::ARCH == "aarch64" {
        "winarm64"
    } else {
        "win64"
    };

    let assets = json
        .get("assets")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let mut chosen: Option<(String, String, u64)> = None;
    let mut sums: Option<String> = None;
    let mut names: Vec<String> = Vec::new();

    for a in &assets {
        let name = a.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let dl = a
            .get("browser_download_url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let size = a.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
        if name.is_empty() {
            continue;
        }
        names.push(name.clone());
        if name.eq_ignore_ascii_case("SHA256SUMS.txt") && !dl.is_empty() {
            sums = Some(with_mirror(mirror, &dl));
        }
        if chosen.is_some() || dl.is_empty() {
            continue;
        }
        let lower = name.to_lowercase();
        if lower.contains("win32") || !lower.contains(want) {
            continue;
        }
        let is_zip = lower.ends_with(".zip");
        if !is_zip {
            continue;
        }
        chosen = Some((name, dl, size));
    }

    let Some((asset_name, asset_url, size)) = chosen else {
        return Err(format!(
            "Không tìm thấy gói scrcpy {want} (.zip) trong bản {tag}. Có: {}",
            names.join(", ")
        ));
    };

    Ok(Release {
        version: tag.trim_start_matches('v').to_string(),
        asset_name,
        asset_url: with_mirror(mirror, &asset_url),
        size,
        sums_url: sums,
    })
}

/// Download, verify (when SHA256SUMS is available), extract to `<core_dir>\<asset-stem>\`.
/// Returns the installed scrcpy.exe path.
pub fn install_release(
    rel: &Release,
    core_dir: &Path,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64, u64, &str),
) -> Result<PathBuf, String> {
    let asset_name = rel
        .asset_name
        .rsplit(|c| c == '/' || c == '\\')
        .next()
        .unwrap_or("")
        .to_string();
    if asset_name.is_empty() {
        return Err("Tên gói tải về rỗng.".to_string());
    }
    let stem = Path::new(&asset_name)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "scrcpy".to_string());

    fs::create_dir_all(core_dir).map_err(|e| format!("Không tạo được thư mục core: {e}"))?;
    let dl_dir = core_dir.join("_download");
    fs::create_dir_all(&dl_dir).map_err(|e| format!("Không tạo được thư mục tải: {e}"))?;
    let zip_path = dl_dir.join(&asset_name);

    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(20))
        .timeout_read(Duration::from_secs(120))
        .build();

    let downloaded = match download_asset(&agent, rel, &zip_path, cancel, &mut *progress) {
        Ok(n) => n,
        Err(e) => {
            let _ = fs::remove_file(&zip_path);
            return Err(e);
        }
    };
    if cancel.load(Ordering::Relaxed) {
        let _ = fs::remove_file(&zip_path);
        let _ = fs::remove_dir(&dl_dir);
        return Err("Đã huỷ".to_string());
    }
    let _ = downloaded;

    if let Some(sums_url) = rel.sums_url.as_deref().filter(|u| !u.is_empty()) {
        match fetch_sums(&agent, sums_url) {
            Ok(text) => {
                if let Some(expected) = find_sum(&text, &asset_name) {
                    let actual = sha256_file(&zip_path)?;
                    if !actual.eq_ignore_ascii_case(&expected) {
                        let _ = fs::remove_file(&zip_path);
                        let _ = fs::remove_dir(&dl_dir);
                        return Err(format!(
                            "SHA256 không khớp (mong đợi {expected}, nhận {actual})."
                        ));
                    }
                }
            }
            Err(_) => {
                // Checksum list unavailable: skip verification, keep installing.
            }
        }
    }

    let exe = match extract_zip(&zip_path, core_dir, &stem, &mut *progress) {
        Ok(p) => p,
        Err(e) => {
            let _ = fs::remove_file(&zip_path);
            let _ = fs::remove_dir(&dl_dir);
            return Err(e);
        }
    };

    let _ = fs::remove_file(&zip_path);
    let _ = fs::remove_dir(&dl_dir);

    if version_of(&exe).is_none() {
        return Err(format!(
            "Đã giải nén nhưng không chạy được {}.",
            exe.display()
        ));
    }
    Ok(absolutize(&exe))
}

fn download_asset(
    agent: &ureq::Agent,
    rel: &Release,
    dest: &Path,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64, u64, &str),
) -> Result<u64, String> {
    let resp = agent
        .get(&rel.asset_url)
        .set("User-Agent", "ScrcpyStudio")
        .call()
        .map_err(|e| format!("Không tải được gói scrcpy: {e}"))?;

    let total = resp
        .header("content-length")
        .and_then(|v| v.trim().parse::<u64>().ok())
        .filter(|n| *n > 0)
        .unwrap_or(rel.size);

    let mut reader = resp.into_reader();
    let mut file = fs::File::create(dest).map_err(|e| format!("Không tạo được file tải: {e}"))?;
    let mut buf = vec![0u8; 64 * 1024];
    let mut done: u64 = 0;
    progress(0, total, "download");
    loop {
        if cancel.load(Ordering::Relaxed) {
            drop(file);
            return Err("Đã huỷ".to_string());
        }
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("Lỗi khi tải: {e}"))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n])
            .map_err(|e| format!("Không ghi được file tải: {e}"))?;
        done += n as u64;
        progress(done, total, "download");
    }
    file.flush().map_err(|e| format!("Không ghi xong file tải: {e}"))?;
    Ok(done)
}

fn fetch_sums(agent: &ureq::Agent, url: &str) -> Result<String, String> {
    let resp = agent
        .get(url)
        .set("User-Agent", "ScrcpyStudio")
        .call()
        .map_err(|e| format!("Không tải được SHA256SUMS: {e}"))?;
    resp.into_string()
        .map_err(|e| format!("Không đọc được SHA256SUMS: {e}"))
}

fn find_sum(text: &str, asset_name: &str) -> Option<String> {
    for line in text.lines() {
        let mut it = line.split_whitespace();
        let Some(hex) = it.next() else { continue };
        let Some(name) = it.next() else { continue };
        let name = name.trim_start_matches('*').trim();
        if name.eq_ignore_ascii_case(asset_name) && hex.len() >= 32 {
            return Some(hex.trim().to_string());
        }
    }
    None
}

fn sha256_file(path: &Path) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    let mut f = fs::File::open(path).map_err(|e| format!("Không mở được file để kiểm tra: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = f
            .read(&mut buf)
            .map_err(|e| format!("Lỗi đọc file để kiểm tra: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for b in digest.iter() {
        hex.push_str(&format!("{b:02x}"));
    }
    Ok(hex)
}

/// Shared top-level directory of every zip entry, if there is exactly one.
fn common_top(names: &[String]) -> Option<String> {
    let mut top: Option<String> = None;
    for raw in names {
        let name = raw.replace('\\', "/");
        if !name.contains('/') {
            return None;
        }
        let seg = name.split('/').next().unwrap_or("");
        if seg.is_empty() || seg == "." || seg == ".." {
            return None;
        }
        match &top {
            None => top = Some(seg.to_string()),
            Some(t) => {
                if t != seg {
                    return None;
                }
            }
        }
    }
    top
}

fn extract_zip(
    zip_path: &Path,
    core_dir: &Path,
    stem: &str,
    progress: &mut dyn FnMut(u64, u64, &str),
) -> Result<PathBuf, String> {
    let file = fs::File::open(zip_path).map_err(|e| format!("Không mở được gói zip: {e}"))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|e| format!("Gói tải về không phải zip hợp lệ: {e}"))?;

    let mut names: Vec<String> = Vec::with_capacity(archive.len());
    for i in 0..archive.len() {
        match archive.by_index(i) {
            Ok(f) => names.push(f.name().to_string()),
            Err(_) => names.push(String::new()),
        }
    }
    let top = common_top(&names);
    let dest_root = match &top {
        Some(t) => core_dir.join(t),
        None => core_dir.join(stem),
    };
    fs::create_dir_all(&dest_root).map_err(|e| format!("Không tạo được thư mục đích: {e}"))?;

    let count = archive.len() as u64;
    for i in 0..archive.len() {
        let mut entry = match archive.by_index(i) {
            Ok(f) => f,
            Err(e) => return Err(format!("Lỗi đọc mục zip #{i}: {e}")),
        };
        let is_dir = entry.name().replace('\\', "/").ends_with('/');
        let Some(safe) = entry.enclosed_name() else {
            continue;
        };
        let rel: PathBuf = match &top {
            Some(t) => match safe.strip_prefix(Path::new(t)) {
                Ok(p) => p.to_path_buf(),
                Err(_) => continue,
            },
            None => safe.clone(),
        };
        if rel.as_os_str().is_empty() {
            continue;
        }
        let dest = dest_root.join(&rel);
        if is_dir {
            fs::create_dir_all(&dest)
                .map_err(|e| format!("Không tạo được thư mục {}: {e}", dest.display()))?;
        } else {
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("Không tạo được thư mục {}: {e}", parent.display()))?;
            }
            let mut out = fs::File::create(&dest)
                .map_err(|e| format!("Không ghi được {}: {e}", dest.display()))?;
            std::io::copy(&mut entry, &mut out)
                .map_err(|e| format!("Lỗi giải nén {}: {e}", dest.display()))?;
        }
        progress(i as u64 + 1, count, "extract");
    }

    find_scrcpy_exe(&dest_root).ok_or_else(|| {
        format!(
            "Không thấy scrcpy.exe trong {}.",
            dest_root.display()
        )
    })
}

fn find_scrcpy_exe(root: &Path) -> Option<PathBuf> {
    let direct = root.join("scrcpy.exe");
    if direct.is_file() {
        return Some(direct);
    }
    walk_for_exe(root, 0)
}

fn walk_for_exe(dir: &Path, depth: u32) -> Option<PathBuf> {
    if depth > 2 {
        return None;
    }
    let rd = fs::read_dir(dir).ok()?;
    let mut dirs: Vec<PathBuf> = Vec::new();
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            dirs.push(p);
        } else if p
            .file_name()
            .map(|n| n.to_string_lossy().eq_ignore_ascii_case("scrcpy.exe"))
            .unwrap_or(false)
        {
            return Some(p);
        }
    }
    dirs.sort();
    for d in dirs {
        if let Some(found) = walk_for_exe(&d, depth + 1) {
            return Some(found);
        }
    }
    None
}

fn absolutize(p: &Path) -> PathBuf {
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|d| d.join(p))
            .unwrap_or_else(|_| p.to_path_buf())
    }
}

/// adb.exe candidates for a core: core folder, custom setting, PATH.
pub fn adb_candidates(core_exe: &Path, custom: &str) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    let mut keys: HashSet<String> = HashSet::new();

    let mut add = |p: PathBuf| {
        if !p.is_file() {
            return;
        }
        if !keys.insert(path_key(&p)) {
            return;
        }
        out.push(p);
    };

    let custom = custom.trim().trim_matches('"');
    if !custom.is_empty() {
        add(PathBuf::from(custom));
    }
    if let Some(dir) = core_exe.parent() {
        add(dir.join("adb.exe"));
    }
    if let Ok(path_env) = std::env::var("PATH") {
        for dir in path_env.split(';') {
            let dir = dir.trim().trim_matches('"');
            if dir.is_empty() {
                continue;
            }
            add(PathBuf::from(dir).join("adb.exe"));
        }
    }
    out
}

pub fn find_adb(core_exe: &Path, custom: &str) -> Option<PathBuf> {
    adb_candidates(core_exe, custom).into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_version_output() {
        let text = "scrcpy 5.0.1 <https://github.com/Genymobile/scrcpy>\n";
        assert_eq!(parse_version_line(text).as_deref(), Some("5.0.1"));
    }

    #[test]
    fn parse_version_with_noise() {
        let text = "adb server version (41) doesn't match this client (39)\nscrcpy 2.4 <https://x>\n";
        assert_eq!(parse_version_line(text).as_deref(), Some("2.4"));
    }

    #[test]
    fn parse_version_missing() {
        assert_eq!(parse_version_line(""), None);
        assert_eq!(parse_version_line("List of devices attached"), None);
    }

    #[test]
    fn version_sorting_is_numeric() {
        assert!(version_key("5.0.1") > version_key("4.9.9"));
        assert!(version_key("3.10") > version_key("3.9"));
        assert_eq!(version_key("2"), version_key("2.0.0"));
    }
}
