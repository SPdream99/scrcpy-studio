use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use std::os::windows::process::CommandExt;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Create a Windows .lnk using WScript.Shell through PowerShell (no unsafe COM).
pub fn create_lnk(
    lnk_path: &Path,
    target: &Path,
    args: &str,
    workdir: &Path,
    icon: Option<&Path>,
    description: &str,
) -> Result<(), String> {
    if let Some(parent) = lnk_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
    }

    let script_text = build_script(lnk_path, target, args, workdir, icon, description);
    let script_path = temp_script_path();
    write_script(&script_path, &script_text)?;

    let mut cmd = Command::new("powershell");
    cmd.arg("-NoProfile")
        .arg("-ExecutionPolicy")
        .arg("Bypass")
        .arg("-File")
        .arg(&script_path)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // Native process creation flags only.
    cmd.creation_flags(CREATE_NO_WINDOW);

    let output = cmd.output();
    let _ = std::fs::remove_file(&script_path);

    let output = output.map_err(|e| format!("cannot run powershell: {e}"))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        let out = String::from_utf8_lossy(&output.stdout);
        let detail = if err.trim().is_empty() { out } else { err };
        return Err(format!(
            "shortcut failed (exit {}): {}",
            output.status.code().unwrap_or(-1),
            detail.trim()
        ));
    }
    if !lnk_path.exists() {
        return Err(format!("shortcut was not created: {}", lnk_path.display()));
    }
    Ok(())
}

pub fn open_in_explorer(path: &Path) {
    let _ = std::process::Command::new("explorer.exe").arg(path).spawn();
}

/// `<Desktop>\<name>` (Desktop resolved through model, so OneDrive redirection works).
pub fn desktop_lnk(name: &str) -> PathBuf {
    crate::model::desktop_dir().join(name)
}

/// `<Start Menu>\Programs\<name>`.
pub fn start_menu_lnk(name: &str) -> PathBuf {
    crate::model::start_menu_dir().join(name)
}

fn build_script(
    lnk_path: &Path,
    target: &Path,
    args: &str,
    workdir: &Path,
    icon: Option<&Path>,
    description: &str,
) -> String {
    let mut s = String::new();
    s.push_str("$ErrorActionPreference = 'Stop'\r\n");
    s.push_str("$ws = New-Object -ComObject WScript.Shell\r\n");
    s.push_str(&format!(
        "$s = $ws.CreateShortcut({})\r\n",
        ps_quote(&path_str(lnk_path))
    ));
    s.push_str(&format!(
        "$s.TargetPath = {}\r\n",
        ps_quote(&path_str(target))
    ));
    s.push_str(&format!("$s.Arguments = {}\r\n", ps_quote(args)));
    s.push_str(&format!(
        "$s.WorkingDirectory = {}\r\n",
        ps_quote(&path_str(workdir))
    ));
    if let Some(icon) = icon {
        s.push_str(&format!(
            "$s.IconLocation = {}\r\n",
            ps_quote(&format!("{},0", path_str(icon)))
        ));
    }
    s.push_str(&format!(
        "$s.Description = {}\r\n",
        ps_quote(description)
    ));
    s.push_str("$s.Save()\r\n");
    s
}

/// Single-quoted PowerShell literal: backslashes stay literal, `'` is doubled.
fn ps_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

fn path_str(p: &Path) -> String {
    p.to_string_lossy().to_string()
}

fn temp_script_path() -> PathBuf {
    std::env::temp_dir().join(format!(
        "scrcpy-studio-lnk-{}-{}.ps1",
        std::process::id(),
        crate::util::now_ms()
    ))
}

/// Windows PowerShell 5.1 reads ANSI unless the file starts with a UTF-8 BOM,
/// which would mangle Vietnamese descriptions.
fn write_script(path: &Path, text: &str) -> Result<(), String> {
    let mut bytes = Vec::with_capacity(text.len() + 3);
    bytes.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
    bytes.extend_from_slice(text.as_bytes());
    std::fs::write(path, &bytes).map_err(|e| format!("cannot write {}: {e}", path.display()))
}
