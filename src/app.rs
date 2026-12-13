use crate::model::{self, AppData, InstanceCfg, Lang, Mode, Theme};
use crate::ui_kit::{self, palette};
use crate::{adb, core, i18n::t, options, persist, proc, shortcut, util};
use egui::{Color32, RichText};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Devices,
    Instances,
    Apps,
    Core,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

pub struct Toast {
    pub text: String,
    pub kind: ToastKind,
    pub at: u64,
}

pub struct AppsCache {
    pub apps: Vec<adb::AppInfo>,
    pub fetched: u64,
    pub loading: bool,
    pub error: Option<String>,
}

pub struct DownloadState {
    pub version: String,
    pub done: u64,
    pub total: u64,
    pub phase: String,
    pub cancel: Arc<AtomicBool>,
}

pub struct EditorState {
    pub cfg: InstanceCfg,
    pub is_new: bool,
    pub app_search: String,
    pub advanced_open: bool,
    pub adv_search: String,
    pub sections: BTreeMap<String, bool>,
}

impl EditorState {
    pub fn new(cfg: InstanceCfg, is_new: bool) -> Self {
        let mut sections = BTreeMap::new();
        for k in ["device", "video", "audio", "window", "input", "device", "record", "camera", "display", "advanced"] {
            sections.insert(k.to_string(), false);
        }
        EditorState {
            cfg,
            is_new,
            app_search: String::new(),
            advanced_open: false,
            adv_search: String::new(),
            sections,
        }
    }
}

#[derive(Default)]
pub struct UiState {
    pub editor: Option<EditorState>,
    pub logs_view: Option<String>,
    pub confirm_delete: Option<String>,
    pub close_confirm: bool,
    pub wireless_open: bool,
    pub connect_addr: String,
    pub pair_addr: String,
    pub pair_code: String,
    pub about_open: bool,
    pub shortcut_menu: Option<String>,
    pub apps_filter: String,
    pub rename: Option<(String, String)>,
}

pub struct ExitView {
    pub code: Option<i32>,
    pub at: u64,
    pub err: Option<String>,
}

pub enum Event {
    Devices(Vec<adb::Device>),
    AdbError(String),
    AdbInfo(String),
    DeviceInfo(String, Option<adb::DeviceInfo>),
    Apps { serial: String, apps: Vec<adb::AppInfo> },
    AppsErr { serial: String, msg: String },
    Cores(Vec<core::CoreInfo>),
    Help(Option<options::HelpSpec>),
    Update(Option<core::Release>),
    DlProgress { done: u64, total: u64, phase: String },
    DlDone(Result<(String, String), String>),
}

pub struct AppState {
    pub data: AppData,
    pub cores: Vec<core::CoreInfo>,
    pub help: Option<options::HelpSpec>,
    pub devices: Vec<adb::Device>,
    pub adb: Option<PathBuf>,
    pub adb_err: Option<String>,
    pub adb_polling: bool,
    pub last_poll: Option<Instant>,
    pub device_info: HashMap<String, (adb::DeviceInfo, u64)>,
    pub info_pending: HashSet<String>,
    pub running: HashMap<String, proc::Running>,
    pub exits: HashMap<String, ExitView>,
    pub logs: HashMap<String, proc::LogBuf>,
    pub apps: HashMap<String, AppsCache>,
    pub update: Option<core::Release>,
    pub update_checking: bool,
    pub dl: Option<DownloadState>,
    pub tab: Tab,
    pub device_sel: Option<String>,
    pub ui: UiState,
    pub toasts: Vec<Toast>,
    pub ipc_rx: Receiver<String>,
    pub api: Option<crate::api::ApiInfo>,
    pub api_rx: Receiver<crate::api::ApiCall>,
    pub api_tx: Sender<crate::api::ApiCall>,
    pub api_stop: Option<Arc<AtomicBool>>,
    pub bridge_path: Option<PathBuf>,
    pub proc_tx: Sender<proc::ProcEvent>,
    pub proc_rx: Receiver<proc::ProcEvent>,
    pub ev_tx: Sender<Event>,
    pub ev_rx: Receiver<Event>,
    pub dirty: bool,
    pub last_save: Instant,
    pub applied_theme: Option<Theme>,
    pub close_confirmed: bool,
    pub pending_launch: Option<String>,
    pub launch_pending: Option<String>,
    pub auto_started: bool,
    pub help_requested_for: Option<String>,
    pub update_checked_at: u64,
    pub ui_fonts_ok: bool,
    pub first_frame: bool,
    pub background_start: bool,
    pub demo: bool,
    pub pending_shot: Option<(PathBuf, Option<Sender<crate::api::ApiResponse>>)>,
    pub pending_scroll: Option<(String, f32)>,
    pub last_window_size: [f32; 2],
}

impl AppState {
    pub fn new(
        cc: &eframe::CreationContext,
        launch: Option<String>,
        initial_tab: Option<String>,
        open_editor: Option<String>,
        background: bool,
        demo: bool,
    ) -> Self {
        let data = persist::load();
        ui_kit::setup_fonts(&cc.egui_ctx);
        ui_kit::apply_style(&cc.egui_ctx, data.settings.theme);
        let (ev_tx, ev_rx) = channel();
        let (proc_tx, proc_rx) = channel();
        let (ipc_tx, ipc_rx) = channel();
        crate::ipc::start(cc.egui_ctx.clone(), ipc_tx);
        let (api_tx, api_rx) = channel();
        let api_stop = Arc::new(AtomicBool::new(false));
        let api = if data.settings.api_enabled {
            crate::api::start(api_tx.clone(), cc.egui_ctx.clone(), api_stop.clone())
        } else {
            crate::api::write_disabled();
            None
        };
        let api_stop = if api.is_some() { Some(api_stop) } else { None };
        let bridge_path = crate::api::install_bridge();

        let mut st = AppState {
            data,
            cores: Vec::new(),
            help: None,
            devices: Vec::new(),
            adb: None,
            adb_err: None,
            adb_polling: false,
            last_poll: None,
            device_info: HashMap::new(),
            info_pending: HashSet::new(),
            running: HashMap::new(),
            exits: HashMap::new(),
            logs: HashMap::new(),
            apps: HashMap::new(),
            update: None,
            update_checking: false,
            dl: None,
            tab: Tab::Devices,
            device_sel: None,
            ui: UiState::default(),
            toasts: Vec::new(),
            ipc_rx,
            api,
            api_rx,
            api_tx,
            api_stop,
            bridge_path,
            proc_tx,
            proc_rx,
            ev_tx: ev_tx.clone(),
            ev_rx,
            dirty: false,
            last_save: Instant::now(),
            applied_theme: None,
            close_confirmed: false,
            pending_launch: launch,
            launch_pending: None,
            auto_started: false,
            help_requested_for: None,
            update_checked_at: 0,
            ui_fonts_ok: ui_kit::fonts_available(),
            first_frame: true,
            background_start: background,
            demo,
            pending_shot: None,
            pending_scroll: None,
            last_window_size: [0.0, 0.0],
        };
        let th = st.data.settings.theme;
        st.applied_theme = Some(th);
        if let Some(tab) = initial_tab {
            st.tab = match tab.as_str() {
                "instances" | "phien" => Tab::Instances,
                "apps" | "ung-dung" => Tab::Apps,
                "core" | "loi" => Tab::Core,
                "settings" | "cai-dat" => Tab::Settings,
                _ => Tab::Devices,
            };
        }
        if let Some(spec) = open_editor {
            if let Some(mode) = spec.strip_prefix("new:") {
                let key: String = mode.chars().filter(|c| *c != '-' && *c != '_').collect();
                st.open_new_instance(Mode::from_key(&key));
            } else if let Some(id) = spec.strip_prefix("id:") {
                st.open_edit_instance(id);
            }
        }
        if demo {
            st.seed_demo();
        }
        st.ensure_adb();
        st.refresh_cores(&cc.egui_ctx);
        st
    }

    fn ev(&self) -> Sender<Event> {
        self.ev_tx.clone()
    }

    pub fn lang(&self) -> Lang {
        self.data.settings.lang
    }

    pub fn theme(&self) -> Theme {
        self.data.settings.theme
    }

    pub fn pal(&self) -> ui_kit::Palette {
        palette(self.data.settings.theme)
    }

    pub fn touch(&mut self) {
        self.dirty = true;
    }

    pub fn toast(&mut self, text: impl Into<String>, kind: ToastKind) {
        let now = ui_clock();
        self.toasts.push(Toast { text: text.into(), kind, at: now });
        if self.toasts.len() > 4 {
            self.toasts.remove(0);
        }
    }

    pub fn toast_err(&mut self, text: impl Into<String>) {
        self.toast(text, ToastKind::Error);
    }

    // ---------- core / adb ----------

    pub fn active_core(&self) -> Option<&core::CoreInfo> {
        if !self.data.settings.active_core.is_empty() {
            let want = self.data.settings.active_core.to_lowercase();
            if let Some(c) = self.cores.iter().find(|c| c.exe.to_string_lossy().to_lowercase() == want) {
                return Some(c);
            }
        }
        self.cores.first()
    }

    pub fn active_core_exe(&self) -> Option<PathBuf> {
        self.active_core().map(|c| c.exe.clone())
    }

    pub fn ensure_adb(&mut self) {
        let core_exe = self.active_core_exe().unwrap_or_default();
        self.adb = core::find_adb(&core_exe, &self.data.settings.adb_path);
        if self.adb.is_none() {
            // try PATH without a core
            self.adb = core::find_adb(std::path::Path::new(""), &self.data.settings.adb_path);
        }
    }

    pub fn refresh_cores(&mut self, ctx: &egui::Context) {
        let active = self.data.settings.active_core.clone();
        let dir = self.data.settings.core_dir.clone();
        let tx = self.ev();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let list = core::discover(&active, &dir);
            let _ = tx.send(Event::Cores(list));
            ctx.request_repaint();
        });
    }

    fn request_help(&mut self, ctx: &egui::Context) {
        let Some(exe) = self.active_core_exe() else { return };
        let key = exe.to_string_lossy().to_lowercase();
        if self.help_requested_for.as_deref() == Some(key.as_str()) {
            return;
        }
        self.help_requested_for = Some(key);
        let tx = self.ev();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let spec = options::load_help(&exe);
            let _ = tx.send(Event::Help(spec));
            ctx.request_repaint();
        });
    }

    pub fn check_update(&mut self, ctx: &egui::Context) {
        if self.update_checking || self.dl.is_some() {
            return;
        }
        self.update_checking = true;
        let repo = self.data.settings.github_repo.clone();
        let mirror = self.data.settings.mirror.clone();
        let tx = self.ev();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let rel = core::fetch_latest(&repo, &mirror).ok();
            let _ = tx.send(Event::Update(rel));
            ctx.request_repaint();
        });
    }

    pub fn download_latest(&mut self, ctx: &egui::Context) {
        if self.dl.is_some() {
            return;
        }
        let Some(rel) = self.update.clone() else {
            self.toast_err(t(self.lang(), "Chưa biết bản mới. Hãy kiểm tra cập nhật trước.", "No release info yet. Check for updates first."));
            return;
        };
        self.download_release(rel, ctx);
    }

    pub fn download_release(&mut self, rel: core::Release, ctx: &egui::Context) {
        if self.dl.is_some() {
            return;
        }
        let cancel = Arc::new(AtomicBool::new(false));
        self.dl = Some(DownloadState {
            version: rel.version.clone(),
            done: 0,
            total: rel.size,
            phase: "download".into(),
            cancel: cancel.clone(),
        });
        let tx = self.ev();
        let dir = PathBuf::from(&self.data.settings.core_dir);
        let ctx2 = ctx.clone();
        std::thread::spawn(move || {
            let mut last_emit = std::time::Instant::now();
            let mut progress = |done: u64, total: u64, phase: &str| {
                if last_emit.elapsed() >= Duration::from_millis(120) {
                    last_emit = std::time::Instant::now();
                    let _ = tx.send(Event::DlProgress { done, total, phase: phase.to_string() });
                }
            };
            let res = core::install_release(&rel, &dir, &cancel, &mut progress);
            let out = match res {
                Ok(exe) => Ok((exe.to_string_lossy().to_string(), rel.version.clone())),
                Err(e) => Err(e),
            };
            let _ = tx.send(Event::DlDone(out));
            ctx2.request_repaint();
        });
    }

    pub fn cancel_download(&mut self) {
        if let Some(d) = &self.dl {
            d.cancel.store(true, Ordering::SeqCst);
        }
    }

    pub fn select_core(&mut self, exe: String, ctx: &egui::Context) {
        self.data.settings.active_core = exe;
        self.help = None;
        self.help_requested_for = None;
        self.touch();
        self.ensure_adb();
        self.request_help(ctx);
    }

    // ---------- devices ----------

    pub fn refresh_devices(&mut self, ctx: &egui::Context) {
        if self.demo {
            return;
        }
        if self.adb_polling {
            return;
        }
        let Some(adb) = self.adb.clone() else {
            self.devices.clear();
            return;
        };
        self.adb_polling = true;
        let tx = self.ev();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            match adb::devices(&adb) {
                Ok(list) => {
                    let _ = tx.send(Event::Devices(list));
                }
                Err(e) => {
                    let _ = tx.send(Event::AdbError(e));
                }
            }
            ctx.request_repaint();
        });
    }

    pub fn request_device_info(&mut self, serial: &str, ctx: &egui::Context) {
        if self.demo {
            return;
        }
        let Some(adb) = self.adb.clone() else { return };
        if self.info_pending.contains(serial) {
            return;
        }
        let fresh = self.device_info.get(serial).map(|(_, at)| ui_clock().saturating_sub(*at) < 30_000).unwrap_or(false);
        if fresh {
            return;
        }
        self.info_pending.insert(serial.to_string());
        let tx = self.ev();
        let serial_owned = serial.to_string();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let info = adb::info(&adb, &serial_owned);
            let _ = tx.send(Event::DeviceInfo(serial_owned, info));
            ctx.request_repaint();
        });
    }

    pub fn load_apps(&mut self, serial: &str, force: bool, ctx: &egui::Context) {
        if self.demo {
            return;
        }
        if serial.is_empty() {
            return;
        }
        let fresh = self.apps.get(serial).map(|c| !force && ui_clock().saturating_sub(c.fetched) < 120_000).unwrap_or(false);
        if fresh {
            return;
        }
        if self.apps.get(serial).map(|c| c.loading).unwrap_or(false) {
            return;
        }
        let Some(adb) = self.adb.clone() else { return };
        let scrcpy = self.active_core_exe();
        let entry = self.apps.entry(serial.to_string()).or_insert_with(|| AppsCache {
            apps: Vec::new(),
            fetched: 0,
            loading: true,
            error: None,
        });
        entry.loading = true;
        let tx = self.ev();
        let serial_owned = serial.to_string();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            match adb::list_apps(&adb, scrcpy.as_deref(), &serial_owned) {
                Ok(apps) => {
                    let _ = tx.send(Event::Apps { serial: serial_owned, apps });
                }
                Err(e) => {
                    let _ = tx.send(Event::AppsErr { serial: serial_owned, msg: e });
                }
            }
            ctx.request_repaint();
        });
    }

    pub fn adb_action<F>(&mut self, label: String, f: F, ctx: &egui::Context)
    where
        F: FnOnce(&std::path::Path) -> Result<String, String> + Send + 'static,
    {
        let Some(adb) = self.adb.clone() else { return };
        let tx = self.ev();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            match f(&adb) {
                Ok(msg) => {
                    let _ = tx.send(Event::AdbInfo(format!("{label}: {}", msg.trim())));
                }
                Err(e) => {
                    let _ = tx.send(Event::AdbError(format!("{label}: {e}")));
                }
            }
            ctx.request_repaint();
        });
    }

    // ---------- instances ----------

    pub fn exit_view(&self, id: &str) -> Option<&ExitView> {
        self.exits.get(id)
    }

    pub fn is_running(&self, id: &str) -> bool {
        self.running.contains_key(id)
    }

    pub fn record_path_for(&self, cfg: &InstanceCfg) -> String {
        if !cfg.record_path.trim().is_empty() {
            let p = PathBuf::from(cfg.record_path.trim());
            if p.is_absolute() {
                return p.to_string_lossy().to_string();
            }
            return model::videos_dir().join(p).to_string_lossy().to_string();
        }
        let ext = cfg
            .opt("record-format")
            .filter(|s| !s.is_empty())
            .unwrap_or("mp4")
            .to_string();
        let name = util::sanitize_filename(&cfg.display_name());
        model::videos_dir()
            .join("Scrcpy Studio")
            .join(format!("{}-{}.{}", name, util::date_stamp(), ext))
            .to_string_lossy()
            .to_string()
    }

    /// Record a launch that never reached the process stage, so the row and log panel still explain why.
    fn mark_failed(&mut self, id: &str, msg: String) {
        let buf: proc::LogBuf = Arc::new(Mutex::new(vec![msg.clone()]));
        self.logs.insert(id.to_string(), buf);
        self.exits.insert(
            id.to_string(),
            ExitView { code: None, at: util::now_ms(), err: Some(msg.clone()) },
        );
        self.toast_err(msg);
    }

    pub fn launch_instance(&mut self, id: &str, ctx: &egui::Context) {
        if self.demo {
            self.toast(
                t(self.lang(), "Chế độ demo: không chạy phiên thật.", "Demo mode: real sessions are disabled."),
                ToastKind::Info,
            );
            return;
        }
        if self.running.contains_key(id) {
            self.toast_err(t(self.lang(), "Phiên này đang chạy.", "This instance is already running."));
            return;
        }
        let Some(mut cfg) = self.data.instances.iter().find(|c| c.id == id).cloned() else {
            self.toast_err(t(self.lang(), "Không tìm thấy phiên.", "Instance not found."));
            return;
        };
        let Some(core) = self.active_core().cloned() else {
            let msg = t(
                self.lang(),
                "Chưa có lõi scrcpy. Mở tab Lõi để tải về.",
                "No scrcpy core yet. Open the Core tab to download it.",
            )
            .to_string();
            self.tab = Tab::Core;
            self.mark_failed(id, msg);
            return;
        };
        if cfg.device.is_empty() {
            if let Some(d) = self.devices.iter().find(|d| d.is_ready()) {
                cfg.device = d.serial.clone();
            }
        }
        if cfg.mode != Mode::Otg && cfg.device.is_empty() {
            let msg = t(
                self.lang(),
                "Chưa chọn thiết bị (hoặc chưa có điện thoại kết nối).",
                "No device selected (or no phone connected).",
            )
            .to_string();
            self.mark_failed(id, msg);
            return;
        }
        let record_file = if cfg.record { Some(self.record_path_for(&cfg)) } else { None };
        if let Some(path) = &record_file {
            if let Some(parent) = PathBuf::from(path).parent() {
                util::ensure_dir(parent);
            }
        }
        let built = options::build(&cfg, self.help.as_ref(), &core.exe, record_file.as_deref());
        util::ensure_dir(&model::logs_dir());
        let log_path = model::logs_dir().join(format!(
            "{}-{}.log",
            util::sanitize_filename(&cfg.display_name()),
            util::date_stamp()
        ));
        let mut envs: Vec<(String, String)> = Vec::new();
        if let Some(adb) = &self.adb {
            envs.push(("ADB".into(), adb.to_string_lossy().to_string()));
        }
        match proc::launch(id, &core.exe, &built.args, &core.dir(), &envs, &log_path, self.proc_tx.clone()) {
            Ok(mut r) => {
                r.warnings = built.warnings.clone();
                self.logs.insert(id.to_string(), r.logs.clone());
                self.running.insert(id.to_string(), r);
                self.exits.remove(id);
                self.toast(
                    format!("{}: {}", cfg.display_name(), t(self.lang(), "đã khởi chạy", "started")),
                    ToastKind::Success,
                );
                if cfg.mode == Mode::App && !cfg.app_pkg.is_empty() {
                    self.push_recent_app(&cfg.device, &cfg.app_pkg);
                }
                for w in &built.warnings {
                    self.toast_err(w.clone());
                }
            }
            Err(e) => {
                let msg = format!("{}: {e}", t(self.lang(), "Không chạy được scrcpy", "Failed to start scrcpy"));
                self.toast_err(msg.clone());
                let buf: proc::LogBuf = Arc::new(Mutex::new(vec![msg]));
                self.logs.insert(id.to_string(), buf);
            }
        }
        let _ = ctx;
    }

    pub fn stop_instance(&mut self, id: &str) {
        if let Some(r) = self.running.get(id) {
            proc::stop(r);
        }
    }

    pub fn stop_all(&mut self) {
        for (_, r) in self.running.iter() {
            proc::stop(r);
        }
    }

    pub fn restart_instance(&mut self, id: &str, ctx: &egui::Context) {
        self.stop_instance(id);
        let id2 = id.to_string();
        let ctx2 = ctx.clone();
        let tx = self.ev();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(700));
            let _ = tx.send(Event::AdbInfo(format!("__restart__{id2}")));
            ctx2.request_repaint();
        });
    }

    pub fn delete_instance(&mut self, id: &str) {
        self.data.instances.retain(|c| c.id != id);
        self.logs.remove(id);
        self.exits.remove(id);
        if let Some(r) = self.running.remove(id) {
            proc::stop(&r);
        }
        self.touch();
    }

    pub fn duplicate_instance(&mut self, id: &str) {
        if let Some(mut c) = self.data.instances.iter().find(|c| c.id == id).cloned() {
            c.id = util::unique_id("i");
            c.name = format!("{} (copy)", c.name);
            c.created = util::now_ms();
            c.shortcut_path.clear();
            self.data.instances.push(c);
            self.touch();
        }
    }

    pub fn push_recent_app(&mut self, serial: &str, pkg: &str) {
        let list = self.data.recent_apps.entry(serial.to_string()).or_default();
        list.retain(|p| p != pkg);
        list.insert(0, pkg.to_string());
        list.truncate(10);
        self.touch();
    }

    pub fn adb_path(&self) -> Option<&std::path::Path> {
        self.adb.as_deref()
    }

    pub fn device_name(&self, serial: &str) -> String {
        if serial.is_empty() {
            return t(self.lang(), "(tự chọn)", "(auto)").to_string();
        }
        self.devices
            .iter()
            .find(|d| d.serial == serial)
            .map(|d| d.title())
            .unwrap_or_else(|| serial.to_string())
    }

    pub fn new_instance_cfg(&self, mode: Mode) -> InstanceCfg {
        let lang = self.lang();
        let device = self
            .device_sel
            .clone()
            .filter(|s| self.devices.iter().any(|d| &d.serial == s))
            .or_else(|| self.devices.iter().find(|d| d.is_ready()).map(|d| d.serial.clone()))
            .unwrap_or_default();
        let n = self.data.instances.iter().filter(|c| c.mode == mode).count() + 1;
        let base = mode.label(lang);
        InstanceCfg::new(format!("{base} {n}"), device, mode)
    }

    pub fn open_new_instance(&mut self, mode: Mode) {
        let cfg = self.new_instance_cfg(mode);
        self.ui.editor = Some(EditorState::new(cfg, true));
    }

    pub fn open_edit_instance(&mut self, id: &str) {
        if let Some(cfg) = self.data.instances.iter().find(|c| c.id == id).cloned() {
            self.ui.editor = Some(EditorState::new(cfg, false));
        }
    }

    /// Persist the editor contents back into the instance list. Returns the instance id.
    pub fn commit_editor(&mut self, run: bool) -> Option<String> {
        let editor = self.ui.editor.take()?;
        let mut cfg = editor.cfg;
        if cfg.name.trim().is_empty() {
            let n = self.data.instances.iter().filter(|c| c.mode == cfg.mode).count() + 1;
            cfg.name = format!("{} {n}", cfg.mode.label(self.lang()));
        }
        if cfg.id.is_empty() {
            cfg.id = util::unique_id("i");
        }
        if cfg.created == 0 {
            cfg.created = util::now_ms();
        }
        let id = cfg.id.clone();
        if let Some(existing) = self.data.instances.iter_mut().find(|c| c.id == id) {
            *existing = cfg;
        } else {
            self.data.instances.push(cfg);
        }
        self.touch();
        if run {
            self.launch_pending = Some(id.clone());
        }
        Some(id)
    }

    pub fn save_now(&mut self) {
        if self.demo {
            self.dirty = false;
            return;
        }
        let _ = persist::save(&self.data);
        self.dirty = false;
        self.last_save = Instant::now();
    }

    /// Populate simulated phones/apps/sessions so the UI can be explored or screenshotted
    /// without a physical device. Never persisted (`save_now` is a no-op in demo mode).
    fn seed_demo(&mut self) {
        use crate::adb::{AppInfo, Device, DeviceInfo};
        let now = util::now_ms();
        let pixel = "R58M123ABC";
        let galaxy = "192.168.1.42:5555";
        self.devices = vec![
            Device {
                serial: pixel.into(),
                state: "device".into(),
                model: "Pixel 8 Pro".into(),
                product: "husky".into(),
                transport: "usb:1-2".into(),
            },
            Device {
                serial: galaxy.into(),
                state: "device".into(),
                model: "Galaxy S23".into(),
                product: "dm3q".into(),
                transport: "tcp".into(),
            },
        ];
        self.device_sel = Some(pixel.into());
        self.device_info.insert(
            pixel.into(),
            (
                DeviceInfo {
                    model: "Pixel 8 Pro".into(),
                    android: "15".into(),
                    sdk: "35".into(),
                    size: "1344x2992".into(),
                    density: "480".into(),
                    battery: "86%".into(),
                },
                now,
            ),
        );
        self.device_info.insert(
            galaxy.into(),
            (
                DeviceInfo {
                    model: "Galaxy S23".into(),
                    android: "14".into(),
                    sdk: "34".into(),
                    size: "1080x2340".into(),
                    density: "450".into(),
                    battery: "71%".into(),
                },
                now,
            ),
        );
        let app = |package: &str, label: &str| AppInfo { package: package.into(), label: label.into() };
        let pixel_apps = vec![
            app("com.android.chrome", "Chrome"),
            app("com.google.android.youtube", "YouTube"),
            app("com.google.android.apps.maps", "Maps"),
            app("com.spotify.music", "Spotify"),
            app("org.telegram.messenger", "Telegram"),
            app("com.google.android.apps.photos", "Photos"),
            app("com.google.android.gm", "Gmail"),
            app("com.discord", "Discord"),
            app("org.mozilla.firefox", "Firefox"),
            app("com.android.settings", "Settings"),
        ];
        let galaxy_apps = vec![
            app("com.sec.android.app.sbrowser", "Samsung Internet"),
            app("com.google.android.youtube", "YouTube"),
            app("com.spotify.music", "Spotify"),
            app("com.whatsapp", "WhatsApp"),
            app("com.android.settings", "Settings"),
        ];
        self.apps.insert(
            pixel.into(),
            AppsCache { apps: pixel_apps, fetched: now, loading: false, error: None },
        );
        self.apps.insert(
            galaxy.into(),
            AppsCache { apps: galaxy_apps, fetched: now, loading: false, error: None },
        );
        self.data
            .recent_apps
            .insert(pixel.into(), vec!["com.android.chrome".into(), "com.spotify.music".into()]);

        let mut mirror = InstanceCfg::new("Điện thoại chính", pixel, Mode::Mirror);
        mirror.set_opt("video-bit-rate", "8M");
        mirror.set_opt("max-fps", "60");
        mirror.set_flag("stay-awake", true);
        mirror.set_flag("turn-screen-off", true);

        let mut vd = InstanceCfg::new("Màn hình ảo · Chrome", pixel, Mode::NewDisplay);
        vd.app_pkg = "com.android.chrome".into();
        vd.set_opt("new-display", "1600x900/240");
        vd.set_opt("max-fps", "60");

        let mut rec = InstanceCfg::new("Ghi hình · Galaxy", galaxy, Mode::RecordOnly);
        rec.record = true;
        rec.set_opt("video-bit-rate", "8M");

        self.data.instances = vec![mirror, vd, rec];
        self.exits.clear();
        self.running.clear();
    }

    /// Ask egui/eframe for a screenshot of our own window. Saved on the next frame.
    pub fn request_screenshot(
        &mut self,
        path: Option<String>,
        ctx: &egui::Context,
        reply: Option<Sender<crate::api::ApiResponse>>,
    ) {
        let path = shot_path(path);
        if let Some(parent) = path.parent() {
            util::ensure_dir(parent);
        }
        if let Some((_, Some(old))) = self.pending_shot.take() {
            let _ = old.send(crate::api::ApiResponse::err(409, "replaced by a newer screenshot request"));
        }
        self.pending_shot = Some((path, reply));
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
        ctx.request_repaint();
    }

    fn poll_screenshots(&mut self, ctx: &egui::Context) {
        let mut images: Vec<std::sync::Arc<egui::ColorImage>> = Vec::new();
        ctx.input(|input| {
            for event in &input.events {
                if let egui::Event::Screenshot { image, .. } = event {
                    images.push(image.clone());
                }
            }
        });
        for image in images {
            let Some((path, reply)) = self.pending_shot.take() else { continue };
            match save_png(&image, &path) {
                Ok(()) => {
                    let shown = path.to_string_lossy().to_string();
                    if reply.is_none() {
                        self.toast(
                            format!("{} {}", t(self.lang(), "Đã lưu ảnh:", "Screenshot saved:"), shown),
                            ToastKind::Success,
                        );
                    }
                    if let Some(r) = reply {
                        let _ = r.send(crate::api::ApiResponse::json(
                            200,
                            serde_json::json!({
                                "path": shown,
                                "width": image.size[0],
                                "height": image.size[1],
                            }),
                        ));
                    }
                }
                Err(e) => {
                    self.toast_err(format!("{}: {e}", t(self.lang(), "Không lưu được ảnh", "Screenshot failed")));
                    if let Some(r) = reply {
                        let _ = r.send(crate::api::ApiResponse::err(500, e));
                    }
                }
            }
        }
    }

    /// One-shot scroll offset requested by the debug API for a named scroll area.
    pub fn debug_scroll(&self, key: &str) -> Option<f32> {
        match &self.pending_scroll {
            Some((k, off)) if k == key => Some(*off),
            _ => None,
        }
    }

    pub fn clear_debug_scroll(&mut self, key: &str) {
        if matches!(&self.pending_scroll, Some((k, _)) if k == key) {
            self.pending_scroll = None;
        }
    }

    pub fn set_tab(&mut self, name: &str) {
        self.tab = match name.trim().to_ascii_lowercase().as_str() {
            "devices" | "thiet-bi" => Tab::Devices,
            "instances" | "phien" => Tab::Instances,
            "apps" | "ung-dung" => Tab::Apps,
            "core" | "loi" => Tab::Core,
            "settings" | "cai-dat" => Tab::Settings,
            _ => self.tab,
        };
    }

    pub fn debug_state_json(&self) -> serde_json::Value {
        serde_json::json!({
            "tab": match self.tab {
                Tab::Devices => "devices",
                Tab::Instances => "instances",
                Tab::Apps => "apps",
                Tab::Core => "core",
                Tab::Settings => "settings",
            },
            "editor": self.ui.editor.as_ref().map(|e| serde_json::json!({
                "is_new": e.is_new,
                "name": e.cfg.display_name(),
                "mode": e.cfg.mode.key(),
            })),
            "logs": self.ui.logs_view,
            "dialog": {
                "close_confirm": self.ui.close_confirm,
                "wireless": self.ui.wireless_open,
                "about": self.ui.about_open,
            },
            "window": {
                "width": self.last_window_size[0],
                "height": self.last_window_size[1],
            },
        })
    }

    /// Create + immediately start an instance for one device (no editor).
    pub fn quick_launch_device(&mut self, serial: &str, mode: Mode, ctx: &egui::Context) {
        let mut cfg = self.new_instance_cfg(mode);
        cfg.device = serial.to_string();
        let short = self.device_name(serial);
        cfg.name = format!("{} · {}", mode.label(self.lang()), short);
        let id = cfg.id.clone();
        self.data.instances.push(cfg);
        self.touch();
        self.launch_instance(&id, ctx);
    }

    /// Start an app on one device: normal mirror with --start-app, or inside a new virtual display.
    pub fn quick_launch_app(&mut self, serial: &str, pkg: &str, label: &str, new_display: bool, ctx: &egui::Context) {
        let mode = if new_display { Mode::NewDisplay } else { Mode::App };
        let mut cfg = self.new_instance_cfg(mode);
        cfg.device = serial.to_string();
        cfg.app_pkg = pkg.to_string();
        cfg.name = format!("{} · {label}", if new_display { t(self.lang(), "Màn hình ảo", "Virtual display") } else { t(self.lang(), "Ứng dụng", "App") });
        let id = cfg.id.clone();
        self.data.instances.push(cfg);
        self.push_recent_app(serial, pkg);
        self.touch();
        self.launch_instance(&id, ctx);
    }

    pub fn create_shortcut(&mut self, id: &str, start_menu: bool) {
        let lang = self.lang();
        let Some(cfg) = self.data.instances.iter().find(|c| c.id == id).cloned() else { return };
        let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("ScrcpyStudio.exe"));
        let workdir = model::executable_dir();
        let target = if start_menu {
            model::start_menu_dir()
        } else {
            model::desktop_dir()
        };
        let name = format!("Scrcpy Studio - {}", util::sanitize_filename(&cfg.display_name()));
        let lnk = target.join(format!("{name}.lnk"));
        let args = format!("--instance \"{}\"", cfg.id);
        match shortcut::create_lnk(&lnk, &exe, &args, &workdir, Some(&exe), &cfg.display_name()) {
            Ok(()) => {
                if let Some(c) = self.data.instances.iter_mut().find(|c| c.id == id) {
                    c.shortcut_path = lnk.to_string_lossy().to_string();
                }
                self.touch();
                self.toast(
                    format!("{} {}", t(lang, "Đã tạo shortcut:", "Shortcut created:"), lnk.display()),
                    ToastKind::Success,
                );
            }
            Err(e) => self.toast_err(format!("{}: {e}", t(lang, "Không tạo được shortcut", "Shortcut failed"))),
        }
    }

    // ---------- events ----------

    fn poll_events(&mut self, ctx: &egui::Context) {
        while let Ok(ev) = self.ev_rx.try_recv() {
            match ev {
                Event::Devices(list) => {
                    self.devices = list;
                    self.adb_err = None;
                    self.adb_polling = false;
                    if self.device_sel.is_none() {
                        self.device_sel = self.devices.iter().find(|d| d.is_ready()).map(|d| d.serial.clone());
                    }
                    if let Some(sel) = self.device_sel.clone() {
                        if !self.devices.iter().any(|d| d.serial == sel) {
                            self.device_sel = self.devices.iter().find(|d| d.is_ready()).map(|d| d.serial.clone());
                        }
                    }
                }
                Event::AdbError(msg) => {
                    self.adb_polling = false;
                    if msg.starts_with("__restart__") {
                        let id = msg.trim_start_matches("__restart__").to_string();
                        self.launch_instance(&id, ctx);
                    } else {
                        self.adb_err = Some(msg);
                    }
                }
                Event::AdbInfo(msg) => {
                    if let Some(rest) = msg.strip_prefix("__restart__") {
                        let id = rest.to_string();
                        self.launch_instance(&id, ctx);
                    } else {
                        self.toast(msg, ToastKind::Info);
                    }
                }
                Event::DeviceInfo(serial, info) => {
                    self.info_pending.remove(&serial);
                    if let Some(i) = info {
                        self.device_info.insert(serial, (i, ui_clock()));
                    }
                }
                Event::Apps { serial, apps } => {
                    let c = self.apps.entry(serial).or_insert_with(|| AppsCache {
                        apps: Vec::new(),
                        fetched: 0,
                        loading: false,
                        error: None,
                    });
                    c.apps = apps;
                    c.loading = false;
                    c.error = None;
                    c.fetched = ui_clock();
                }
                Event::AppsErr { serial, msg } => {
                    if let Some(c) = self.apps.get_mut(&serial) {
                        c.loading = false;
                        c.error = Some(msg);
                    }
                }
                Event::Cores(list) => {
                    self.cores = list;
                    let exists = self
                        .cores
                        .iter()
                        .any(|c| c.exe.to_string_lossy().to_lowercase() == self.data.settings.active_core.to_lowercase());
                    if !exists {
                        if let Some(best) = self.cores.first() {
                            self.data.settings.active_core = best.exe.to_string_lossy().to_string();
                            self.help = None;
                            self.help_requested_for = None;
                            self.touch();
                        }
                    }
                    self.ensure_adb();
                    self.request_help(ctx);
                    if self.update_checked_at == 0 {
                        self.update_checked_at = util::now_ms();
                        self.check_update(ctx);
                    }
                }
                Event::Help(spec) => {
                    self.help = spec;
                }
                Event::Update(rel) => {
                    self.update_checking = false;
                    self.update = rel;
                }
                Event::DlProgress { done, total, phase } => {
                    if let Some(d) = &mut self.dl {
                        d.done = done;
                        d.total = if total > 0 { total } else { d.total };
                        d.phase = phase;
                    }
                }
                Event::DlDone(res) => {
                    self.dl = None;
                    match res {
                        Ok((exe, ver)) => {
                            self.data.settings.active_core = exe;
                            self.help = None;
                            self.help_requested_for = None;
                            self.touch();
                            self.toast(
                                format!("{} scrcpy {ver}", t(self.lang(), "Đã cài lõi", "Core installed")),
                                ToastKind::Success,
                            );
                            self.refresh_cores(ctx);
                            self.ensure_adb();
                        }
                        Err(e) => self.toast_err(format!("{}: {e}", t(self.lang(), "Tải lõi thất bại", "Core download failed"))),
                    }
                }
            }
        }

        // IPC commands from shortcut launches
        while let Ok(cmd) = self.ipc_rx.try_recv() {
            let cmd = cmd.trim().to_string();
            if let Some(id) = cmd.strip_prefix("launch:") {
                self.pending_launch = Some(id.trim().to_string());
            }
            if cmd == "show" {
                // window is already visible; nothing to do (egui has no maximise)
            }
        }

        // deferred auto-start / CLI launch
        let ready = self.active_core().is_some() && self.help.is_some();
        if ready {
            if !self.auto_started {
                self.auto_started = true;
                let ids: Vec<String> = self
                    .data
                    .instances
                    .iter()
                    .filter(|c| c.auto_start)
                    .map(|c| c.id.clone())
                    .collect();
                for id in ids {
                    self.launch_instance(&id, ctx);
                }
            }
            if let Some(id) = self.pending_launch.clone() {
                if self.data.instances.iter().any(|c| c.id == id) {
                    self.pending_launch = None;
                    self.tab = Tab::Instances;
                    self.launch_instance(&id, ctx);
                }
            }
        }
    }

    fn poll_proc(&mut self) {
        while let Ok(ev) = self.proc_rx.try_recv() {
            match ev {
                proc::ProcEvent::Line { .. } => {}
                proc::ProcEvent::Exited { id, code, error } => {
                    self.running.remove(&id);
                    let ok = code == Some(0) && error.is_none();
                    self.exits.insert(id.clone(), ExitView { code, at: util::now_ms(), err: error.clone() });
                    if self.data.settings.notify_on_exit && !ok {
                        let name = self
                            .data
                            .instances
                            .iter()
                            .find(|c| c.id == id)
                            .map(|c| c.display_name())
                            .unwrap_or_else(|| id.clone());
                        let detail = error.unwrap_or_else(|| format!("exit code {:?}", code));
                        self.toast_err(format!("{name}: {detail}"));
                    }
                }
            }
        }
    }

    fn autosave(&mut self) {
        if self.demo {
            self.dirty = false;
            return;
        }
        if self.dirty && self.last_save.elapsed() > Duration::from_millis(1200) {
            let _ = persist::save(&self.data);
            self.dirty = false;
            self.last_save = Instant::now();
        }
    }

    fn maybe_poll(&mut self, ctx: &egui::Context) {
        if self.demo {
            return;
        }
        let due = self.last_poll.map(|t| t.elapsed() > Duration::from_millis(2000)).unwrap_or(true);
        if due && self.adb.is_some() {
            self.last_poll = Some(Instant::now());
            self.refresh_devices(ctx);
        }
        if let Some(sel) = self.device_sel.clone() {
            if self.devices.iter().any(|d| d.serial == sel && d.is_ready()) {
                self.request_device_info(&sel, ctx);
            }
        }
    }

    fn apply_theme_if_needed(&mut self, ctx: &egui::Context) {
        if self.applied_theme != Some(self.data.settings.theme) {
            ui_kit::apply_style(ctx, self.data.settings.theme);
            self.applied_theme = Some(self.data.settings.theme);
        }
    }

    // ---------- shell ----------

    fn top_bar(&mut self, ctx: &egui::Context) {
        let p = self.pal();
        let lang = self.lang();
        egui::TopBottomPanel::top("topbar")
            .exact_height(58.0)
            .frame(egui::Frame::default().fill(p.panel).inner_margin(egui::Margin::symmetric(16, 10)))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(RichText::new("Scrcpy Studio").size(17.0).strong());
                    ui.add_space(14.0);
                    let tabs = [
                        (Tab::Devices, t(lang, "Thiết bị", "Devices")),
                        (Tab::Instances, t(lang, "Phiên", "Instances")),
                        (Tab::Apps, t(lang, "Ứng dụng", "Apps")),
                        (Tab::Core, t(lang, "Lõi scrcpy", "Core")),
                    ];
                    for (tab, label) in tabs {
                        let selected = self.tab == tab;
                        let text = if tab == Tab::Devices && !self.devices.is_empty() {
                            format!("{label} {}", self.devices.len())
                        } else if tab == Tab::Instances && !self.running.is_empty() {
                            format!("{label} {}/{}", self.running.len(), self.data.instances.len())
                        } else {
                            label.to_string()
                        };
                        let btn = egui::Button::new(
                            RichText::new(text)
                                .color(if selected { Color32::WHITE } else { p.muted })
                                .size(13.5),
                        )
                        .fill(if selected { p.accent } else { Color32::TRANSPARENT })
                        .stroke(egui::Stroke::NONE)
                        .corner_radius(egui::CornerRadius::same(7));
                        if ui.add(btn).clicked() {
                            self.tab = tab;
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let gear = egui::Button::new(RichText::new(t(lang, "Cài đặt", "Settings")).color(p.muted).size(13.0))
                            .fill(Color32::TRANSPARENT)
                            .stroke(egui::Stroke::NONE);
                        if ui.add(gear).clicked() {
                            self.tab = Tab::Settings;
                        }
                        if let Some(c) = self.active_core() {
                            let ver = c.version.clone();
                            let has_update = self.update.as_ref().map(|u| version_gt(&u.version, &ver)).unwrap_or(false);
                            if has_update {
                                let u = self.update.clone().unwrap();
                                if ui_kit::primary(ui, &format!("{} {}", t(lang, "Cập nhật", "Update"), u.version)).clicked() {
                                    self.tab = Tab::Core;
                                    self.download_release(u, ctx);
                                }
                            }
                            ui_kit::pill(ui, &format!("scrcpy {ver}"), p.success, true);
                        } else {
                            ui_kit::pill(ui, t(lang, "Chưa có lõi", "No core"), p.danger, true);
                        }
                    });
                });
            });
    }

    fn status_bar(&mut self, ctx: &egui::Context) {
        let p = self.pal();
        let lang = self.lang();
        egui::TopBottomPanel::bottom("statusbar")
            .exact_height(28.0)
            .frame(egui::Frame::default().fill(p.panel).inner_margin(egui::Margin::symmetric(16, 4)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (dot, text) = if self.adb.is_none() {
                        (p.warn, t(lang, "Chưa có adb", "adb not found").to_string())
                    } else if let Some(e) = &self.adb_err {
                        (p.danger, format!("adb: {}", util::truncate_middle(e, 70)))
                    } else {
                        (p.success, format!("adb · {} {}", self.devices.len(), t(lang, "thiết bị", "devices")))
                    };
                    ui_kit::status_dot(ui, dot, 9.0);
                    ui_kit::small(ui, text);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui_kit::small(ui, format!("v{}", model::APP_VERSION));
                        if let Some(api) = &self.api {
                            ui.add_space(10.0);
                            ui_kit::pill(ui, &format!("MCP :{}", api.port), p.accent, false);
                        }
                        ui.add_space(10.0);
                        if !self.running.is_empty() {
                            ui_kit::status_dot(ui, p.success, 8.0);
                            ui_kit::small(
                                ui,
                                format!("{} {}", self.running.len(), t(lang, "phiên đang chạy", "running")),
                            );
                        }
                        ui.add_space(10.0);
                        if std::env::var("SCRCPY_STUDIO_DEBUG").is_ok() {
                            let ptr = ctx.pointer_latest_pos().map(|p| format!("{:.0},{:.0}", p.x, p.y)).unwrap_or_else(|| "none".into());
                            let sr = ctx.screen_rect();
                            ui_kit::small(ui, format!("ptr {ptr} · screen {:.0}x{:.0}", sr.width(), sr.height()));
                        }
                    });
                });
            });
    }

    fn sidebar(&mut self, ctx: &egui::Context) {
        let p = self.pal();
        let lang = self.lang();
        let tab = self.tab;
        let devices_ready = self.devices.iter().filter(|d| d.is_ready()).count();
        let cores = self.active_core().map(|c| c.version.clone());
        let update_available = self
            .update
            .as_ref()
            .map(|u| cores.as_deref().map(|v| version_gt(&u.version, v)).unwrap_or(true))
            .unwrap_or(false);
        let running = self.running.len();
        let total = self.data.instances.len();
        let api_port = self.api.as_ref().map(|a| a.port);

        egui::SidePanel::left("sidebar")
            .exact_width(214.0)
            .resizable(false)
            .frame(
                egui::Frame::default()
                    .fill(p.panel)
                    .inner_margin(egui::Margin { left: 12, right: 12, top: 14, bottom: 12 }),
            )
            .show(ctx, |ui| {
                // Brand
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(30.0, 30.0), egui::Sense::hover());
                    ui.painter().rect_filled(rect, egui::CornerRadius::same(8), p.accent);
                    ui_kit::paint_icon(ui.painter(), rect.shrink(7.0), ui_kit::Icon::Play, egui::Color32::WHITE);
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("Scrcpy Studio").size(14.5).strong());
                        ui.label(
                            egui::RichText::new("điều khiển · MCP")
                                .size(10.5)
                                .color(p.muted),
                        );
                    });
                });
                ui.add_space(18.0);
                ui_kit::section_label(ui, t(lang, "Điều khiển", "Control"));
                if ui_kit::nav_item(
                    ui,
                    ui_kit::Icon::Devices,
                    t(lang, "Thiết bị", "Devices"),
                    tab == Tab::Devices,
                    Some(format!("{devices_ready}")),
                )
                .clicked()
                {
                    self.tab = Tab::Devices;
                }
                if ui_kit::nav_item(
                    ui,
                    ui_kit::Icon::Display,
                    t(lang, "Phiên", "Instances"),
                    tab == Tab::Instances,
                    Some(if running > 0 { format!("{running}/{total}") } else { format!("{total}") }),
                )
                .clicked()
                {
                    self.tab = Tab::Instances;
                }
                if ui_kit::nav_item(
                    ui,
                    ui_kit::Icon::App,
                    t(lang, "Ứng dụng", "Apps"),
                    tab == Tab::Apps,
                    None,
                )
                .clicked()
                {
                    self.tab = Tab::Apps;
                }
                ui.add_space(12.0);
                ui_kit::section_label(ui, t(lang, "Hệ thống", "System"));
                if ui_kit::nav_item(
                    ui,
                    ui_kit::Icon::Core,
                    t(lang, "Lõi scrcpy", "scrcpy core"),
                    tab == Tab::Core,
                    cores.clone(),
                )
                .clicked()
                {
                    self.tab = Tab::Core;
                }
                if ui_kit::nav_item(
                    ui,
                    ui_kit::Icon::Settings,
                    t(lang, "Cài đặt", "Settings"),
                    tab == Tab::Settings,
                    None,
                )
                .clicked()
                {
                    self.tab = Tab::Settings;
                }

                // Footer status, pinned to the bottom.
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    ui.add_space(2.0);
                    if self.demo {
                        ui.label(egui::RichText::new("demo data").size(10.0).color(p.warn));
                        ui.add_space(4.0);
                    }
                    ui.label(egui::RichText::new(format!("v{}", model::APP_VERSION)).size(10.5).color(p.muted));
                    ui.add_space(6.0);
                    if update_available {
                        let r = ui.add(
                            egui::Label::new(
                                egui::RichText::new(t(lang, "Có bản lõi mới", "Core update available"))
                                    .size(11.0)
                                    .color(p.warn),
                            )
                            .sense(egui::Sense::click()),
                        );
                        if r.clicked() {
                            self.tab = Tab::Core;
                        }
                        ui.add_space(4.0);
                    }
                    let mcp_txt = match api_port {
                        Some(port) => format!("MCP · :{port}"),
                        None => t(lang, "MCP đang tắt", "MCP off").to_string(),
                    };
                    let mcp = ui.add(
                        egui::Label::new(
                            egui::RichText::new(mcp_txt)
                                .size(11.0)
                                .color(if api_port.is_some() { p.success } else { p.muted }),
                        )
                        .sense(egui::Sense::click()),
                    );
                    if mcp.clicked() {
                        self.tab = Tab::Settings;
                    }
                    ui.add_space(4.0);
                    let adb_txt = match &self.adb {
                        Some(_) => format!(
                            "{} · {} {}",
                            t(lang, "adb sẵn sàng", "adb ready"),
                            devices_ready,
                            t(lang, "máy", "devices")
                        ),
                        None => t(lang, "chưa có adb", "adb missing").to_string(),
                    };
                    let adb = ui.add(
                        egui::Label::new(
                            egui::RichText::new(adb_txt)
                                .size(11.0)
                                .color(if self.adb.is_some() { p.muted } else { p.warn }),
                        )
                        .sense(egui::Sense::click()),
                    );
                    if adb.clicked() {
                        self.tab = Tab::Core;
                    }
                    ui_kit::hsep(ui);
                });
            });
    }

    fn toasts_ui(&mut self, ctx: &egui::Context) {
        if self.toasts.is_empty() {
            return;
        }
        let p = self.pal();
        let now = ui_clock();
        self.toasts.retain(|t| now.saturating_sub(t.at) < 6000);
        if self.toasts.is_empty() {
            return;
        }
        egui::Area::new(egui::Id::new("toasts"))
            .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-18.0, -44.0))
            .interactable(false)
            .show(ctx, |ui| {
                ui.set_max_width(380.0);
                ui.vertical(|ui| {
                    for toast in self.toasts.iter() {
                        let color = match toast.kind {
                            ToastKind::Info => p.accent,
                            ToastKind::Success => p.success,
                            ToastKind::Error => p.danger,
                        };
                        egui::Frame::default()
                            .fill(p.surface_hi)
                            .stroke(egui::Stroke::new(1.0, color.gamma_multiply(0.5_f32)))
                            .corner_radius(egui::CornerRadius::same(8))
                            .inner_margin(egui::Margin::symmetric(12, 8))
                            .show(ui, |ui| {
                                ui.set_max_width(340.0);
                                ui.add(
                                    egui::Label::new(RichText::new(&toast.text).size(12.5).color(p.text))
                                        .wrap(),
                                );
                            });
                    }
                });
            });
    }

    fn close_check(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested()) {
            if self.close_confirmed {
                self.shutdown(ctx);
                return;
            }
            if self.running.is_empty() {
                self.shutdown(ctx);
                return;
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if self.data.settings.confirm_close {
                self.ui.close_confirm = true;
            } else {
                self.close_confirmed = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    fn shutdown(&mut self, ctx: &egui::Context) {
        if let Some(stop) = &self.api_stop {
            stop.store(true, Ordering::SeqCst);
        }
        if let Some(api) = &self.api {
            crate::api::clear_file(api.port);
        }
        if !self.demo {
            let _ = persist::save(&self.data);
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        let p = self.pal();
        let lang = self.lang();
        if self.ui.close_confirm {
            egui::Window::new(t(lang, "Thoát Scrcpy Studio", "Exit Scrcpy Studio"))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.label(format!(
                        "{} {}",
                        self.running.len(),
                        t(lang, "phiên đang chạy. Bạn muốn làm gì?", "instances are running. What do you want to do?")
                    ));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui_kit::primary(ui, t(lang, "Dừng tất cả & thoát", "Stop all & exit")).clicked() {
                            self.stop_all();
                            self.ui.close_confirm = false;
                            self.close_confirmed = true;
                            self.shutdown(ctx);
                        }
                        if ui_kit::ghost(ui, t(lang, "Giữ phiên & thoát", "Keep sessions & exit")).clicked() {
                            self.ui.close_confirm = false;
                            self.close_confirmed = true;
                            self.shutdown(ctx);
                        }
                        if ui_kit::ghost(ui, t(lang, "Ở lại", "Stay")).clicked() {
                            self.ui.close_confirm = false;
                        }
                    });
                });
        }
        if let Some(id) = self.ui.confirm_delete.clone() {
            let name = self
                .data
                .instances
                .iter()
                .find(|c| c.id == id)
                .map(|c| c.display_name())
                .unwrap_or_default();
            egui::Window::new(t(lang, "Xoá phiên", "Delete instance"))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.label(format!("{} \"{}\"?", t(lang, "Xoá phiên", "Delete instance"), name));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui_kit::danger_button(ui, t(lang, "Xoá", "Delete")).clicked() {
                            self.delete_instance(&id);
                            self.ui.confirm_delete = None;
                        }
                        if ui_kit::ghost(ui, t(lang, "Huỷ", "Cancel")).clicked() {
                            self.ui.confirm_delete = None;
                        }
                    });
                });
        }
        if self.ui.wireless_open {
            let mut open = true;
            egui::Window::new(t(lang, "Kết nối không dây", "Wireless connection"))
                .collapsible(false)
                .resizable(false)
                .open(&mut open)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.label(t(
                        lang,
                        "Điện thoại và PC cùng mạng Wi-Fi. Bật gỡ lỗi USB trước để lấy địa chỉ.",
                        "Phone and PC on the same Wi-Fi. Enable USB debugging first to get the address.",
                    ));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label(t(lang, "Địa chỉ", "Address"));
                        ui.add(egui::TextEdit::singleline(&mut self.ui.connect_addr).hint_text("192.168.1.20:5555").desired_width(180.0));
                        if ui_kit::primary(ui, t(lang, "Kết nối", "Connect")).clicked() {
                            let addr = self.ui.connect_addr.trim().to_string();
                            if !addr.is_empty() {
                                self.adb_action(t(lang, "Kết nối", "Connect").to_string(), move |adb| adb::connect(adb, &addr), ctx);
                            }
                        }
                    });
                    ui.add_space(10.0);
                    ui.label(RichText::new(t(lang, "Ghép nối (Android 11+)", "Pair (Android 11+)")).strong());
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut self.ui.pair_addr).hint_text("ip:port").desired_width(140.0));
                        ui.add(egui::TextEdit::singleline(&mut self.ui.pair_code).hint_text(t(lang, "Mã 6 số", "6-digit code")).desired_width(90.0));
                        if ui_kit::ghost(ui, t(lang, "Ghép nối", "Pair")).clicked() {
                            let addr = self.ui.pair_addr.trim().to_string();
                            let code = self.ui.pair_code.trim().to_string();
                            if !addr.is_empty() && !code.is_empty() {
                                self.adb_action(t(lang, "Ghép nối", "Pair").to_string(), move |adb| adb::pair(adb, &addr, &code), ctx);
                            }
                        }
                    });
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui_kit::ghost(ui, t(lang, "Bật TCP/IP 5555 (qua USB)", "Enable TCP/IP 5555 (USB)")).clicked() {
                            if let Some(sel) = self.device_sel.clone() {
                                self.adb_action("tcpip".into(), move |adb| adb::tcpip(adb, &sel, 5555), ctx);
                            }
                        }
                        if ui_kit::ghost(ui, t(lang, "Khởi động lại adb", "Restart adb")).clicked() {
                            self.adb_action("adb".into(), |adb| {
                                let _ = adb::kill_server(adb);
                                adb::start_server(adb)
                            }, ctx);
                        }
                    });
                });
            self.ui.wireless_open = open;
        }
        if self.ui.about_open {
            let mut open = true;
            egui::Window::new(t(lang, "Giới thiệu", "About"))
                .collapsible(false)
                .resizable(false)
                .open(&mut open)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.label(RichText::new(model::APP_NAME).size(18.0).strong());
                    ui_kit::small(ui, format!("v{} · native Rust/egui", model::APP_VERSION));
                    ui.add_space(8.0);
                    ui.label(t(
                        lang,
                        "GUI quản lý scrcpy: nhiều thiết bị, nhiều phiên, màn hình ảo, mở app, shortcut.",
                        "scrcpy GUI manager: multiple devices, instances, virtual displays, app launch, shortcuts.",
                    ));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("scrcpy:");
                        ui.hyperlink_to("github.com/Genymobile/scrcpy", "https://github.com/Genymobile/scrcpy");
                    });
                    ui_kit::small(ui, t(lang, "Lõi scrcpy tải riêng, không kèm trong app.", "The scrcpy core is downloaded separately, not bundled."));
                });
            self.ui.about_open = open;
        }
    }
}

pub fn shot_path(path: Option<String>) -> PathBuf {
    match path.map(|p| p.trim().to_string()).filter(|p| !p.is_empty()) {
        Some(p) => {
            let p = PathBuf::from(p);
            if p.is_absolute() {
                p
            } else {
                model::shots_dir().join(p)
            }
        }
        None => model::shots_dir().join(format!("shot-{}.png", util::date_stamp())),
    }
}

fn save_png(image: &egui::ColorImage, path: &std::path::Path) -> Result<(), String> {    let [w, h] = image.size;
    let mut rgba = Vec::with_capacity(w * h * 4);
    for px in &image.pixels {
        rgba.extend_from_slice(&[px.r(), px.g(), px.b(), px.a()]);
    }
    image::save_buffer_with_format(
        path,
        &rgba,
        w as u32,
        h as u32,
        image::ColorType::Rgba8,
        image::ImageFormat::Png,
    )
    .map_err(|e| e.to_string())
}

pub fn ui_clock() -> u64 {    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    let s = START.get_or_init(Instant::now);
    s.elapsed().as_millis() as u64
}

pub fn version_gt(a: &str, b: &str) -> bool {
    parse_ver(a) > parse_ver(b)
}

fn parse_ver(v: &str) -> (u32, u32, u32) {
    let mut it = v.trim().trim_start_matches('v').split('.');
    let a = it.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let b = it.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let c = it
        .next()
        .and_then(|s| s.split(|c: char| !c.is_ascii_digit()).next().and_then(|s| s.parse().ok()))
        .unwrap_or(0);
    (a, b, c)
}

impl eframe::App for AppState {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.last_window_size = { let s = ctx.screen_rect().size(); [s.x, s.y] };
        self.poll_screenshots(ctx);
        if self.first_frame {
            self.first_frame = false;
            if !self.background_start {
                // Some multi-monitor/DPI setups create the window minimized or off-screen.
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(1120.0, 620.0)));
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(40.0, 40.0)));
            }
        }
        self.apply_theme_if_needed(ctx);
        self.process_api(ctx);
        self.poll_events(ctx);
        self.poll_proc();        self.autosave();
        self.maybe_poll(ctx);
        self.close_check(ctx);

        self.sidebar(ctx);
        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(self.pal().bg).inner_margin(egui::Margin::same(18)))
            .show(ctx, |ui| match self.tab {
                Tab::Devices => crate::ui::devices::show(ui, self, ctx),
                Tab::Instances => crate::ui::instances::show(ui, self, ctx),
                Tab::Apps => crate::ui::apps::show(ui, self, ctx),
                Tab::Core => crate::ui::core_tab::show(ui, self, ctx),
                Tab::Settings => crate::ui::settings_tab::show(ui, self, ctx),
            });

        crate::ui::editor::show(self, ctx);
        crate::ui::logs::show(self, ctx);
        self.dialogs(ctx);
        self.toasts_ui(ctx);

        if let Some(id) = self.launch_pending.take() {
            self.launch_instance(&id, ctx);
        }

        if !self.running.is_empty() || self.dl.is_some() || self.adb_polling {
            ctx.request_repaint_after(Duration::from_millis(400));
        }
    }
}

// re-export used by UI modules
pub use crate::model::Lang as UiLang;
pub type InstMap = BTreeMap<String, String>;

