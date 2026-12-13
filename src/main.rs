#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod adb;
mod api;
mod app;
mod core;
mod i18n;
mod ipc;
mod model;
mod options;
mod persist;
mod proc;
mod shortcut;
mod ui;
mod ui_kit;
mod util;

fn main() -> eframe::Result<()> {
    std::panic::set_hook(Box::new(|info| {
        let dir = model::data_dir();
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join("panic.log"), format!("{info:?}\n"));
    }));
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut launch: Option<String> = None;
    let mut show_only = true;
    let mut initial_tab: Option<String> = None;
    let mut open_editor: Option<String> = None;
    let mut background = false;
    let mut demo = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--demo" => {
                demo = true;
            }
            "--background" | "--bg" => {
                background = true;
                show_only = false;
            }
            "--instance" | "--launch" => {
                if i + 1 < args.len() {
                    launch = Some(args[i + 1].clone());
                    show_only = false;
                    i += 1;
                }
            }
            "--tab" => {
                if i + 1 < args.len() {
                    initial_tab = Some(args[i + 1].clone());
                    show_only = false;
                    i += 1;
                }
            }
            "--edit" => {
                if i + 1 < args.len() {
                    open_editor = Some(format!("id:{}", args[i + 1]));
                    show_only = false;
                    i += 1;
                }
            }
            "--new" => {
                if i + 1 < args.len() {
                    open_editor = Some(format!("new:{}", args[i + 1]));
                    show_only = false;
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }

    // Single instance: forward to the running window and exit.
    match &launch {
        Some(id) => {
            if ipc::send(&format!("launch:{id}")) {
                return Ok(());
            }
        }
        None => {
            if show_only && ipc::send("show") {
                return Ok(());
            }
        }
    }

    let icon = egui::IconData {
        rgba: include_bytes!("../assets/icon_256.rgba").to_vec(),
        width: 256,
        height: 256,
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1120.0, 620.0])
            .with_min_inner_size([960.0, 560.0])
            .with_title(model::APP_NAME)
            .with_app_id("ScrcpyStudio")
            .with_active(!background)
            .with_position([40.0, 40.0])
            .with_icon(icon),
        ..Default::default()
    };

    dark_title_bar();

    let launch_clone = launch.clone();
    let tab_clone = initial_tab.clone();
    let editor_clone = open_editor.clone();
    eframe::run_native(
        model::APP_NAME,
        options,
        Box::new(move |cc| {
            Ok(Box::new(app::AppState::new(
                cc,
                launch_clone.clone(),
                tab_clone.clone(),
                editor_clone.clone(),
                background,
                demo,
            )))
        }),
    )
}

/// Ask DWM for the dark title bar so the native frame matches the app theme.
fn dark_title_bar() {
    std::thread::spawn(|| {
        #[link(name = "user32")]
        extern "system" {
            fn FindWindowW(class: *const u16, title: *const u16) -> isize;
        }
        #[link(name = "dwmapi")]
        extern "system" {
            fn DwmSetWindowAttribute(hwnd: isize, attr: u32, value: *const std::ffi::c_void, size: u32) -> i32;
        }
        let title: Vec<u16> = "Scrcpy Studio\0".encode_utf16().collect();
        for _ in 0..60 {
            std::thread::sleep(std::time::Duration::from_millis(100));
            let hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
            if hwnd != 0 {
                let dark: i32 = 1;
                let pv = &dark as *const i32 as *const std::ffi::c_void;
                unsafe {
                    // 20 = DWMWA_USE_IMMERSIVE_DARK_MODE (19 on older Windows 10 builds)
                    DwmSetWindowAttribute(hwnd, 20, pv, 4);
                    DwmSetWindowAttribute(hwnd, 19, pv, 4);
                }
                break;
            }
        }
    });
}

