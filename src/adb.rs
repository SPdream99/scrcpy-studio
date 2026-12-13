use std::collections::HashSet;
use std::path::Path;
use std::process::{Command, Stdio};

/// CREATE_NO_WINDOW — hides the console for adb/scrcpy children.
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[cfg(windows)]
fn hide_console(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_console(_cmd: &mut Command) {}

#[derive(Clone, Debug, Default)]
pub struct Device {
    pub serial: String,
    pub state: String,
    pub model: String,
    pub product: String,
    pub transport: String,
}

impl Device {
    pub fn is_ready(&self) -> bool {
        self.state == "device"
    }
    pub fn title(&self) -> String {
        if self.model.is_empty() {
            self.serial.clone()
        } else {
            self.model.clone()
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct DeviceInfo {
    pub model: String,
    pub android: String,
    pub sdk: String,
    pub size: String,
    pub density: String,
    pub battery: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppInfo {
    pub package: String,
    pub label: String,
}

const KNOWN_STATES: [&str; 6] = [
    "device",
    "offline",
    "unauthorized",
    "recovery",
    "sideload",
    "bootloader",
];

fn run_in(dir: Option<&Path>, exe: &Path, args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new(exe);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(d) = dir {
        cmd.current_dir(d);
    }
    hide_console(&mut cmd);
    let out = cmd
        .output()
        .map_err(|e| format!("Không chạy được {}: {e}", exe.display()))?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if out.status.success() {
        Ok(stdout)
    } else {
        let code = out
            .status
            .code()
            .map(|c| c.to_string())
            .unwrap_or_else(|| "?".to_string());
        let msg = if stderr.is_empty() {
            stdout
        } else if stdout.is_empty() {
            stderr
        } else {
            format!("{stderr}\n{stdout}")
        };
        Err(format!("adb lỗi (code {code}): {msg}"))
    }
}

fn run(adb: &Path, args: &[&str]) -> Result<String, String> {
    run_in(None, adb, args)
}

pub fn devices(adb: &Path) -> Result<Vec<Device>, String> {
    let out = run(adb, &["devices", "-l"])?;
    let mut list: Vec<Device> = out.lines().filter_map(parse_device_line).collect();
    list.sort_by(|a, b| b.is_ready().cmp(&a.is_ready()));
    Ok(list)
}

pub fn info(adb: &Path, serial: &str) -> Option<DeviceInfo> {
    let prop = |key: &str| -> String {
        run(adb, &["-s", serial, "shell", "getprop", key])
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
    };

    let model = prop("ro.product.model");
    let android = prop("ro.build.version.release");
    let sdk = prop("ro.build.version.sdk");
    let size = run(adb, &["-s", serial, "shell", "wm", "size"])
        .map(|s| parse_wm_size(&s))
        .unwrap_or_default();
    let density = run(adb, &["-s", serial, "shell", "wm", "density"])
        .map(|s| parse_wm_density(&s))
        .unwrap_or_default();
    let battery = run(adb, &["-s", serial, "shell", "dumpsys", "battery"])
        .map(|s| parse_battery(&s))
        .unwrap_or_default();

    let d = DeviceInfo {
        model,
        android,
        sdk,
        size,
        density,
        battery,
    };
    if d.model.is_empty()
        && d.android.is_empty()
        && d.sdk.is_empty()
        && d.size.is_empty()
        && d.density.is_empty()
        && d.battery.is_empty()
    {
        None
    } else {
        Some(d)
    }
}

/// `Physical size: 1080x2400` (or `Override size:`) -> "1080x2400".
pub fn parse_wm_size(s: &str) -> String {
    let mut physical = String::new();
    let mut other = String::new();
    for line in s.lines() {
        let Some((k, v)) = line.trim().split_once(':') else {
            continue;
        };
        let key = k.trim().to_ascii_lowercase();
        let val = v.trim();
        if val.is_empty() {
            continue;
        }
        if key == "physical size" {
            physical = val.to_string();
        } else if key == "override size" && other.is_empty() {
            other = val.to_string();
        }
    }
    if physical.is_empty() {
        other
    } else {
        physical
    }
}

/// `Physical density: 420` (or `Override density:`) -> "420".
pub fn parse_wm_density(s: &str) -> String {
    let mut physical = String::new();
    let mut other = String::new();
    for line in s.lines() {
        let Some((k, v)) = line.trim().split_once(':') else {
            continue;
        };
        let key = k.trim().to_ascii_lowercase();
        let val = v.trim();
        if val.is_empty() {
            continue;
        }
        if key == "physical density" {
            physical = val.to_string();
        } else if key == "override density" && other.is_empty() {
            other = val.to_string();
        }
    }
    if physical.is_empty() {
        other
    } else {
        physical
    }
}

/// `level: 84` -> "84%".
pub fn parse_battery(s: &str) -> String {
    for line in s.lines() {
        let Some((k, v)) = line.trim().split_once(':') else {
            continue;
        };
        if k.trim().eq_ignore_ascii_case("level") {
            let v = v.trim();
            if !v.is_empty() {
                return format!("{v}%");
            }
        }
    }
    String::new()
}

pub fn connect(adb: &Path, addr: &str) -> Result<String, String> {
    run(adb, &["connect", addr.trim()])
}

pub fn pair(adb: &Path, addr: &str, code: &str) -> Result<String, String> {
    run(adb, &["pair", addr.trim(), code.trim()])
}

pub fn tcpip(adb: &Path, serial: &str, port: u16) -> Result<String, String> {
    let port = port.to_string();
    run(adb, &["-s", serial, "tcpip", port.as_str()])
}

pub fn disconnect(adb: &Path, addr: &str) -> Result<String, String> {
    run(adb, &["disconnect", addr.trim()])
}

pub fn start_server(adb: &Path) -> Result<String, String> {
    run(adb, &["start-server"])
}

pub fn kill_server(adb: &Path) -> Result<String, String> {
    run(adb, &["kill-server"])
}

/// List launchable apps. Prefers `scrcpy --list-apps` (labels included), falls back to `adb shell pm list packages -3`.
pub fn list_apps(adb: &Path, scrcpy: Option<&Path>, serial: &str) -> Result<Vec<AppInfo>, String> {
    if let Some(sc) = scrcpy {
        if let Ok(out) = run_in(sc.parent(), sc, &["--list-apps", "-s", serial]) {
            let mut apps = parse_app_list(&out);
            if !apps.is_empty() {
                sort_apps(&mut apps);
                return Ok(apps);
            }
        }
    }

    let out = run(adb, &["-s", serial, "shell", "pm", "list", "packages", "-3"])?;
    let mut apps: Vec<AppInfo> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for line in out.lines() {
        let Some(pkg) = line.trim().strip_prefix("package:") else {
            continue;
        };
        let pkg = pkg.trim();
        if pkg.is_empty() || !seen.insert(pkg.to_string()) {
            continue;
        }
        apps.push(AppInfo {
            package: pkg.to_string(),
            label: pkg.to_string(),
        });
    }
    sort_apps(&mut apps);
    Ok(apps)
}

fn sort_apps(apps: &mut [AppInfo]) {
    apps.sort_by(|a, b| a.label.to_lowercase().cmp(&b.label.to_lowercase()));
}

fn parse_app_list(text: &str) -> Vec<AppInfo> {
    let mut out: Vec<AppInfo> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for line in text.lines() {
        if let Some(a) = parse_app_line(line) {
            if seen.insert(a.package.clone()) {
                out.push(a);
            }
        }
    }
    out
}

fn is_package_name(tok: &str) -> bool {
    let mut parts = tok.split('.');
    let Some(first) = parts.next() else {
        return false;
    };
    if first.is_empty() || !first.chars().next().map(|c| c.is_ascii_alphabetic()).unwrap_or(false) {
        return false;
    }
    if !first.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return false;
    }
    let mut segments = 0;
    for p in parts {
        if p.is_empty() || !p.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return false;
        }
        segments += 1;
    }
    segments >= 1
}

/// ` * com.android.chrome (Chrome)` -> package + label.
pub fn parse_app_line(line: &str) -> Option<AppInfo> {
    let raw = line
        .trim_start_matches(|c: char| c == '*' || c == '-' || c.is_whitespace())
        .trim();
    if raw.is_empty() {
        return None;
    }

    let mut search_from = 0usize;
    let mut found: Option<(String, usize)> = None;
    for tok in raw.split_whitespace() {
        let Some(pos) = raw[search_from..].find(tok) else {
            break;
        };
        let start = search_from + pos;
        let end = start + tok.len();
        search_from = end;
        if is_package_name(tok) {
            found = Some((tok.to_string(), end));
            break;
        }
    }
    let (package, end) = found?;

    let mut label = raw[end..].trim().to_string();
    if label.starts_with('(') {
        let inner = label.trim_start_matches('(');
        label = match inner.find(')') {
            Some(i) => inner[..i].trim().to_string(),
            None => inner.trim().to_string(),
        };
    }
    if label.is_empty() {
        label = package.clone();
    }
    Some(AppInfo { package, label })
}

pub fn parse_device_line(line: &str) -> Option<Device> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('*') || line.starts_with("List of devices") {
        return None;
    }
    let mut it = line.split_whitespace();
    let serial = it.next()?.to_string();
    let state = it.next()?.to_string();
    if !KNOWN_STATES.contains(&state.as_str()) {
        return None;
    }
    let mut d = Device {
        serial,
        state,
        ..Default::default()
    };
    for tok in it {
        let Some((k, v)) = tok.split_once(':') else {
            continue;
        };
        match k {
            "model" => d.model = v.to_string(),
            "product" => d.product = v.to_string(),
            "usb" => d.transport = tok.to_string(),
            _ => {}
        }
    }
    Some(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_devices_line() {
        let line = "R58M123ABC            device usb:1-1 product:beyond1q model:SM_G973F device:beyond1 transport_id:4";
        let d = super::parse_device_line(line).unwrap();
        assert_eq!(d.serial, "R58M123ABC");
        assert_eq!(d.state, "device");
        assert_eq!(d.model, "SM_G973F");
        assert_eq!(d.transport, "usb:1-1");
        assert!(d.is_ready());
    }

    #[test]
    fn parse_devices_header_and_network() {
        assert!(super::parse_device_line("List of devices attached").is_none());
        assert!(super::parse_device_line("   ").is_none());
        assert!(super::parse_device_line("adb server version (41) doesn't match this client (39)").is_none());
        let d = super::parse_device_line("192.168.1.5:5555     unauthorized").unwrap();
        assert_eq!(d.state, "unauthorized");
        assert!(!d.is_ready());
    }

    #[test]
    fn parse_app_with_label() {
        let a = super::parse_app_line(" * com.android.chrome (Chrome)").unwrap();
        assert_eq!(a.package, "com.android.chrome");
        assert_eq!(a.label, "Chrome");
    }

    #[test]
    fn parse_app_without_label() {
        let a = super::parse_app_line(" - org.mozilla.firefox").unwrap();
        assert_eq!(a.package, "org.mozilla.firefox");
        assert_eq!(a.label, "org.mozilla.firefox");
    }

    #[test]
    fn parse_app_ignores_noise() {
        assert!(super::parse_app_line("").is_none());
        assert!(super::parse_app_line("scrcpy 5.0.1 <https://github.com/Genymobile/scrcpy>").is_none());
        assert!(super::parse_app_line("No apps").is_none());
    }

    #[test]
    fn parse_wm_size_output() {
        assert_eq!(
            super::parse_wm_size("Physical size: 1080x2400\n"),
            "1080x2400"
        );
        assert_eq!(
            super::parse_wm_size("Physical size: 1080x2400\nOverride size: 720x1600\n"),
            "1080x2400"
        );
        assert_eq!(super::parse_wm_size("Override size: 720x1600\n"), "720x1600");
        assert_eq!(super::parse_wm_size(""), "");
    }

    #[test]
    fn parse_wm_density_output() {
        assert_eq!(
            super::parse_wm_density("Physical density: 420\n"),
            "420"
        );
        assert_eq!(
            super::parse_wm_density("Physical density: 440\nOverride density: 503\n"),
            "440"
        );
        assert_eq!(super::parse_wm_density(""), "");
    }

    #[test]
    fn parse_battery_output() {
        let s = "Current Battery Service state:\n  AC powered: false\n  USB powered: true\n  level: 84\n  scale: 100\n";
        assert_eq!(super::parse_battery(s), "84%");
        assert_eq!(super::parse_battery(""), "");
    }
}
