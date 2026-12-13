use crate::model::{self, AppData};
use std::fs;
use std::path::PathBuf;

pub fn state_file() -> PathBuf {
    model::data_dir().join("state.json")
}

pub fn load() -> AppData {
    let path = state_file();
    match fs::read_to_string(&path) {
        Ok(text) => match serde_json::from_str::<AppData>(&text) {
            Ok(mut d) => {
                if d.settings.core_dir.is_empty() {
                    d.settings.core_dir = model::default_core_dir().to_string_lossy().to_string();
                }
                if d.settings.github_repo.is_empty() {
                    d.settings.github_repo = "Genymobile/scrcpy".into();
                }
                d
            }
            Err(e) => {
                let _ = fs::copy(&path, path.with_extension("json.bad"));
                eprintln!("state.json parse error: {e}");
                AppData::default()
            }
        },
        Err(_) => AppData::default(),
    }
}

pub fn save(d: &AppData) -> Result<(), String> {
    let dir = model::data_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("create data dir: {e}"))?;
    fs::create_dir_all(&d.settings.core_dir).ok();
    let text = serde_json::to_string_pretty(d).map_err(|e| format!("serialize: {e}"))?;
    let path = state_file();
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, text).map_err(|e| format!("write state: {e}"))?;
    fs::rename(&tmp, &path).map_err(|e| format!("replace state: {e}"))?;
    Ok(())
}
