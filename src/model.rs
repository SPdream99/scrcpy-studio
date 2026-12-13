use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

pub const APP_NAME: &str = "Scrcpy Studio";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
pub enum Lang {
    #[default]
    Vi,
    En,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Hash, Default)]
pub enum Mode {
    #[default]
    Mirror,
    NewDisplay,
    Camera,
    App,
    RecordOnly,
    Otg,
}

impl Mode {
    pub const ALL: [Mode; 6] = [
        Mode::Mirror,
        Mode::NewDisplay,
        Mode::Camera,
        Mode::App,
        Mode::RecordOnly,
        Mode::Otg,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Mode::Mirror => "mirror",
            Mode::NewDisplay => "newdisplay",
            Mode::Camera => "camera",
            Mode::App => "app",
            Mode::RecordOnly => "record",
            Mode::Otg => "otg",
        }
    }

    pub fn from_key(s: &str) -> Mode {
        match s {
            "newdisplay" => Mode::NewDisplay,
            "camera" => Mode::Camera,
            "app" => Mode::App,
            "record" => Mode::RecordOnly,
            "otg" => Mode::Otg,
            _ => Mode::Mirror,
        }
    }

    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Mode::Mirror, Lang::Vi) => "Gương màn hình",
            (Mode::Mirror, Lang::En) => "Mirror",
            (Mode::NewDisplay, Lang::Vi) => "Màn hình ảo",
            (Mode::NewDisplay, Lang::En) => "Virtual display",
            (Mode::Camera, Lang::Vi) => "Camera",
            (Mode::Camera, Lang::En) => "Camera",
            (Mode::App, Lang::Vi) => "Mở ứng dụng",
            (Mode::App, Lang::En) => "Start app",
            (Mode::RecordOnly, Lang::Vi) => "Chỉ ghi hình",
            (Mode::RecordOnly, Lang::En) => "Record only",
            (Mode::Otg, Lang::Vi) => "OTG (chuột/phím)",
            (Mode::Otg, Lang::En) => "OTG (kb/mouse)",
        }
    }

    /// Short tagline used on mode cards (one line).
    pub fn short_hint(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Mode::Mirror, Lang::Vi) => "Xem và điều khiển máy",
            (Mode::Mirror, Lang::En) => "View and control",
            (Mode::NewDisplay, Lang::Vi) => "Màn hình phụ độc lập",
            (Mode::NewDisplay, Lang::En) => "Extra virtual screen",
            (Mode::Camera, Lang::Vi) => "Camera điện thoại → PC",
            (Mode::Camera, Lang::En) => "Phone camera → PC",
            (Mode::App, Lang::Vi) => "Mở app khi bắt đầu",
            (Mode::App, Lang::En) => "Launch an app",
            (Mode::RecordOnly, Lang::Vi) => "Ghi ra tệp, không cửa sổ",
            (Mode::RecordOnly, Lang::En) => "Record to file",
            (Mode::Otg, Lang::Vi) => "Chuột/phím qua cáp OTG",
            (Mode::Otg, Lang::En) => "Mouse/keyboard over OTG",
        }
    }

    pub fn hint(self, lang: Lang) -> &'static str {        match (self, lang) {
            (Mode::Mirror, Lang::Vi) => "Xem và điều khiển màn hình điện thoại trên PC.",
            (Mode::Mirror, Lang::En) => "View and control the phone screen on the PC.",
            (Mode::NewDisplay, Lang::Vi) => "Tạo màn hình ảo riêng trên máy (như một màn hình phụ), giữ nguyên màn hình chính.",
            (Mode::NewDisplay, Lang::En) => "Create a separate virtual display, leaving the main screen untouched.",
            (Mode::Camera, Lang::Vi) => "Truyền camera điện thoại về PC (Android 12+).",
            (Mode::Camera, Lang::En) => "Stream the phone camera to the PC (Android 12+).",
            (Mode::App, Lang::Vi) => "Mở một ứng dụng cụ thể ngay khi bắt đầu phiên.",
            (Mode::App, Lang::En) => "Launch a specific app as the session starts.",
            (Mode::RecordOnly, Lang::Vi) => "Ghi màn hình ra file, không hiện cửa sổ trên PC.",
            (Mode::RecordOnly, Lang::En) => "Record the screen to a file without a PC window.",
            (Mode::Otg, Lang::Vi) => "Dùng chuột/phím như cắm trực tiếp qua cáp OTG (không cần adb).",
            (Mode::Otg, Lang::En) => "Use keyboard/mouse as if plugged over OTG (no adb).",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InstanceCfg {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub device: String,
    #[serde(default)]
    pub mode: Mode,
    #[serde(default)]
    pub app_pkg: String,
    #[serde(default)]
    pub app_force_stop: bool,
    /// long option name -> value ("" means the flag/option is present without value)
    #[serde(default)]
    pub opts: BTreeMap<String, String>,
    #[serde(default)]
    pub extra_args: String,
    #[serde(default)]
    pub record: bool,
    #[serde(default)]
    pub record_path: String,
    #[serde(default)]
    pub auto_start: bool,
    #[serde(default)]
    pub created: u64,
    #[serde(default)]
    pub shortcut_path: String,
}

impl InstanceCfg {
    pub fn new(name: impl Into<String>, device: impl Into<String>, mode: Mode) -> Self {
        let mut cfg = InstanceCfg {
            id: crate::util::unique_id("i"),
            name: name.into(),
            device: device.into(),
            mode,
            app_pkg: String::new(),
            app_force_stop: false,
            opts: BTreeMap::new(),
            extra_args: String::new(),
            record: false,
            record_path: String::new(),
            auto_start: false,
            created: crate::util::now_ms(),
            shortcut_path: String::new(),
        };
        cfg.apply_mode_defaults();
        cfg
    }

    pub fn apply_mode_defaults(&mut self) {
        match self.mode {
            Mode::Mirror => {}
            Mode::NewDisplay => {
                if !self.opts.contains_key("new-display") {
                    self.opts.insert("new-display".into(), String::new());
                }
            }
            Mode::Camera => {
                self.opts.insert("video-source".into(), "camera".into());
            }
            Mode::App => {}
            Mode::RecordOnly => {
                self.record = true;
                self.opts.insert("no-playback".into(), String::new());
            }
            Mode::Otg => {
                self.opts.insert("otg".into(), String::new());
            }
        }
    }

    pub fn opt(&self, key: &str) -> Option<&str> {
        self.opts.get(key).map(|s| s.as_str())
    }

    pub fn has(&self, key: &str) -> bool {
        self.opts.contains_key(key)
    }

    pub fn set_flag(&mut self, key: &str, on: bool) {
        if on {
            self.opts.entry(key.to_string()).or_default();
        } else {
            self.opts.remove(key);
        }
    }

    pub fn set_opt(&mut self, key: &str, value: &str) {
        self.opts.insert(key.to_string(), value.to_string());
    }

    pub fn display_name(&self) -> String {
        if self.name.trim().is_empty() {
            format!("{} #{}", self.mode.label(Lang::En), util_short_id(&self.id))
        } else {
            self.name.clone()
        }
    }
}

fn util_short_id(id: &str) -> String {
    let t = id.trim_start_matches('i');
    t.chars().rev().take(4).collect::<Vec<_>>().into_iter().rev().collect()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Preset {
    pub id: String,
    pub name: String,
    pub mode: Mode,
    pub opts: BTreeMap<String, String>,
    pub extra_args: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    pub lang: Lang,
    pub theme: Theme,
    /// Full path to the scrcpy.exe currently used.
    pub active_core: String,
    /// Root folder where downloaded cores are installed.
    pub core_dir: String,
    /// Custom adb.exe path (empty = auto: core adb, then PATH).
    pub adb_path: String,
    /// Optional download mirror prefix (e.g. https://ghfast.top/)
    pub mirror: String,
    pub github_repo: String,
    pub confirm_close: bool,
    pub notify_on_exit: bool,
    pub sidebar_hint: bool,
    /// Local HTTP/MCP endpoint toggle (Settings → MCP).
    #[serde(default = "default_true")]
    pub api_enabled: bool,
}

fn default_true() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            lang: Lang::Vi,
            theme: Theme::Dark,
            active_core: String::new(),
            core_dir: default_core_dir().to_string_lossy().to_string(),
            adb_path: String::new(),
            mirror: String::new(),
            github_repo: "Genymobile/scrcpy".into(),
            confirm_close: true,
            notify_on_exit: true,
            sidebar_hint: true,
            api_enabled: true,
        }
    }
}

#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct AppData {
    #[serde(default)]
    pub settings: Settings,
    #[serde(default)]
    pub instances: Vec<InstanceCfg>,
    #[serde(default)]
    pub presets: Vec<Preset>,
    /// serial -> package names, most recently used first
    #[serde(default)]
    pub recent_apps: BTreeMap<String, Vec<String>>,
}

pub fn executable_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn data_dir() -> PathBuf {
    match std::env::var("APPDATA") {
        Ok(v) => PathBuf::from(v).join("ScrcpyStudio"),
        Err(_) => executable_dir().join("data"),
    }
}

pub fn local_dir() -> PathBuf {
    match std::env::var("LOCALAPPDATA") {
        Ok(v) => PathBuf::from(v).join("ScrcpyStudio"),
        Err(_) => data_dir(),
    }
}

pub fn default_core_dir() -> PathBuf {
    local_dir().join("core")
}

pub fn logs_dir() -> PathBuf {
    data_dir().join("logs")
}

pub fn shots_dir() -> PathBuf {
    data_dir().join("shots")
}

pub fn user_home() -> PathBuf {
    std::env::var("USERPROFILE").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("."))
}

pub fn desktop_dir() -> PathBuf {
    let home = user_home();
    let onedrive_desktop = home.join("OneDrive").join("Desktop");
    if onedrive_desktop.is_dir() {
        onedrive_desktop
    } else {
        home.join("Desktop")
    }
}

pub fn videos_dir() -> PathBuf {
    user_home().join("Videos")
}

pub fn start_menu_dir() -> PathBuf {
    match std::env::var("APPDATA") {
        Ok(v) => PathBuf::from(v)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs"),
        Err(_) => data_dir(),
    }
}
