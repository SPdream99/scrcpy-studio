use crate::app::{AppState, ToastKind};
use crate::i18n::t;
use crate::model::{self, Lang, Theme};
use crate::shortcut;
use crate::ui_kit::{card, ghost, page_header, pill, primary, small};
use crate::util;
use egui::{RichText, Ui};

pub fn show(ui: &mut Ui, st: &mut AppState, ctx: &egui::Context) {
    let lang = st.lang();
    let p = st.pal();

    let mut settings_sa = egui::ScrollArea::vertical()
        .id_salt("settings-scroll")
        .auto_shrink([false, false]);
    if let Some(off) = st.debug_scroll("settings") {
        settings_sa = settings_sa.vertical_scroll_offset(off);
    }
    settings_sa.show(ui, |ui| {
        page_header(
            ui,
            t(lang, "Cài đặt", "Settings"),
            t(
                lang,
                "Thay đổi được lưu khi bấm Lưu cài đặt hoặc khi thoát app.",
                "Changes are saved with Save settings or when the app exits.",
            ),
            |_ui| {},
        );

        let mut dirty = false;
        let mut pick_core = false;
        let mut apply_core = false;
        let mut pick_adb = false;
        let mut auto_adb = false;
        let mut open_data = false;
        let mut about = false;
        let mut save = false;

        card(ui, |ui| {
            egui::Grid::new("settings_form")
                .num_columns(2)
                .spacing([22.0, 11.0])
                .min_col_width(120.0)
                .show(ui, |ui| {
                    // language
                    label_cell(ui, p.muted, t(lang, "Ngôn ngữ", "Language"));
                    ui.horizontal(|ui| {
                        if ui
                            .selectable_value(&mut st.data.settings.lang, Lang::Vi, "Tiếng Việt")
                            .changed()
                        {
                            dirty = true;
                        }
                        if ui
                            .selectable_value(&mut st.data.settings.lang, Lang::En, "English")
                            .changed()
                        {
                            dirty = true;
                        }
                    });
                    ui.end_row();

                    // theme
                    label_cell(ui, p.muted, t(lang, "Giao diện", "Theme"));
                    ui.horizontal(|ui| {
                        if ui
                            .selectable_value(&mut st.data.settings.theme, Theme::Dark, t(lang, "Tối", "Dark"))
                            .changed()
                        {
                            dirty = true;
                        }
                        if ui
                            .selectable_value(&mut st.data.settings.theme, Theme::Light, t(lang, "Sáng", "Light"))
                            .changed()
                        {
                            dirty = true;
                        }
                    });
                    ui.end_row();

                    // confirm close
                    label_cell(ui, p.muted, t(lang, "Thoát app", "Closing"));
                    if ui
                        .checkbox(
                            &mut st.data.settings.confirm_close,
                            t(
                                lang,
                                "Hỏi khi thoát lúc có phiên chạy",
                                "Ask before quitting while sessions run",
                            ),
                        )
                        .changed()
                    {
                        dirty = true;
                    }
                    ui.end_row();

                    // notify on error exit
                    label_cell(ui, p.muted, t(lang, "Thông báo", "Notifications"));
                    if ui
                        .checkbox(
                            &mut st.data.settings.notify_on_exit,
                            t(lang, "Thông báo khi phiên thoát lỗi", "Notify when a session exits with an error"),
                        )
                        .changed()
                    {
                        dirty = true;
                    }
                    ui.end_row();

                    // core dir
                    label_cell(ui, p.muted, t(lang, "Thư mục lõi", "Core folder"));
                    ui.horizontal(|ui| {
                        if ui
                            .add(
                                egui::TextEdit::singleline(&mut st.data.settings.core_dir)
                                    .desired_width(300.0)
                                    .font(egui::TextStyle::Monospace),
                            )
                            .changed()
                        {
                            dirty = true;
                        }
                        pick_core = ghost(ui, t(lang, "Chọn…", "Choose…")).clicked();
                        apply_core = ghost(ui, t(lang, "Áp dụng", "Apply")).clicked();
                    });
                    ui.end_row();

                    // custom adb
                    label_cell(ui, p.muted, t(lang, "adb tuỳ chỉnh", "Custom adb"));
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            if ui
                                .add(
                                    egui::TextEdit::singleline(&mut st.data.settings.adb_path)
                                        .desired_width(280.0)
                                        .hint_text(t(
                                            lang,
                                            "Tự động: lõi scrcpy, rồi PATH",
                                            "Auto: scrcpy core, then PATH",
                                        ))
                                        .font(egui::TextStyle::Monospace),
                                )
                                .changed()
                            {
                                dirty = true;
                            }
                            pick_adb = ghost(ui, t(lang, "Chọn…", "Choose…")).clicked();
                            auto_adb = ghost(ui, t(lang, "Tự động", "Automatic")).clicked();
                        });
                        small(
                            ui,
                            t(
                                lang,
                                "Để trống để app tự tìm adb.exe.",
                                "Leave empty to let the app find adb.exe.",
                            ),
                        );
                    });
                    ui.end_row();

                    // github repo
                    label_cell(ui, p.muted, t(lang, "GitHub repo", "GitHub repo"));
                    ui.vertical(|ui| {
                        if ui
                            .add(
                                egui::TextEdit::singleline(&mut st.data.settings.github_repo)
                                    .desired_width(240.0)
                                    .font(egui::TextStyle::Monospace),
                            )
                            .changed()
                        {
                            dirty = true;
                        }
                        small(
                            ui,
                            t(
                                lang,
                                "Nguồn tải lõi scrcpy, dạng owner/repo.",
                                "Source of scrcpy releases, as owner/repo.",
                            ),
                        );
                    });
                    ui.end_row();

                    // mirror
                    label_cell(ui, p.muted, t(lang, "Mirror tải xuống", "Download mirror"));
                    ui.vertical(|ui| {
                        if ui
                            .add(
                                egui::TextEdit::singleline(&mut st.data.settings.mirror)
                                    .desired_width(240.0)
                                    .hint_text("https://ghfast.top/")
                                    .font(egui::TextStyle::Monospace),
                            )
                            .changed()
                        {
                            dirty = true;
                        }
                        small(ui, "https://ghfast.top/ (tuỳ chọn / optional)");
                    });
                    ui.end_row();
                });
        });

        if dirty {
            st.touch();
        }

        // pickers + actions (kept outside the grid so no field borrow is alive)
        if pick_core {
            let cur = st.data.settings.core_dir.clone();
            if let Some(dir) = rfd::FileDialog::new().set_directory(cur.as_str()).pick_folder() {
                st.data.settings.core_dir = dir.to_string_lossy().to_string();
                st.touch();
                st.refresh_cores(ctx);
            }
        }
        if apply_core {
            st.touch();
            st.refresh_cores(ctx);
        }
        if pick_adb {
            let cur = st.data.settings.adb_path.clone();
            let mut dlg = rfd::FileDialog::new();
            if !cur.trim().is_empty() {
                dlg = dlg.set_directory(cur.as_str());
            }
            if let Some(file) = dlg.add_filter("adb", &["exe"]).pick_file() {
                st.data.settings.adb_path = file.to_string_lossy().to_string();
                st.touch();
                st.ensure_adb();
            }
        }
        if auto_adb {
            st.data.settings.adb_path.clear();
            st.touch();
            st.ensure_adb();
        }

        ui.add_space(12.0);
        ui.horizontal(|ui| {
            save = primary(ui, t(lang, "Lưu cài đặt", "Save settings")).clicked();
            open_data = ghost(ui, t(lang, "Mở thư mục dữ liệu", "Open data folder")).clicked();
            about = ghost(ui, t(lang, "Giới thiệu", "About")).clicked();
        });
        ui.add_space(4.0);
        small(ui, format!("Scrcpy Studio v{}", env!("CARGO_PKG_VERSION")));

        if save {
            st.save_now();
            let l = st.lang();
            st.toast(t(l, "Đã lưu cài đặt", "Settings saved"), ToastKind::Success);
        }
        if open_data {
            shortcut::open_in_explorer(&model::data_dir());
        }
        if about {
            st.ui.about_open = true;
        }

        ui.add_space(16.0);
        paths_card(ui, st);
        ui.add_space(14.0);
        mcp_card(ui, st);
        ui.add_space(14.0);
        debug_card(ui, st);
        ui.add_space(14.0);
    });
    st.clear_debug_scroll("settings");
}

fn debug_card(ui: &mut Ui, st: &mut AppState) {
    let lang = st.lang();
    let p = st.pal();
    card(ui, |ui| {
        ui.label(RichText::new(t(lang, "Chẩn đoán & chụp màn hình", "Diagnostics & screenshots")).strong().size(15.0));
        ui.add_space(4.0);
        ui.label(
            RichText::new(t(
                lang,
                "App tự chụp cửa sổ của chính nó (không dùng chụp màn hình hệ thống) và lưu PNG. Có thể điều khiển nền qua HTTP/MCP mà không chiếm chuột, bàn phím.",
                "The app captures its own window framebuffer (no OS screen grab) and saves a PNG. It can be driven in the background over HTTP/MCP without touching mouse or keyboard.",
            ))
            .size(12.5)
            .color(p.muted),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if primary(ui, t(lang, "Chụp màn hình ngay", "Capture now")).clicked() {
                let path = crate::app::shot_path(None);
                st.request_screenshot(Some(path.to_string_lossy().to_string()), ui.ctx(), None);
            }
            if ghost(ui, t(lang, "Mở thư mục ảnh", "Open screenshots")).clicked() {
                shortcut::open_in_explorer(&model::shots_dir());
            }
        });
        ui.add_space(4.0);
        small(
            ui,
            format!("{} {}", t(lang, "Ảnh lưu tại", "Saved in"), model::shots_dir().to_string_lossy()),
        );
        ui.add_space(4.0);
        small(
            ui,
            t(
                lang,
                "Nền: POST /api/debug/tab · /scroll · /editor · /size · /screenshot (kèm token trong api.json).",
                "Background: POST /api/debug/tab · /scroll · /editor · /size · /screenshot (token in api.json).",
            ),
        );
    });
}

fn label_cell(ui: &mut Ui, color: egui::Color32, text: &str) {
    ui.label(RichText::new(text).size(13.0).color(color));
}

fn paths_card(ui: &mut Ui, st: &AppState) {    let lang = st.lang();
    let p = st.pal();
    let core_dir = st.data.settings.core_dir.clone();
    let rows: Vec<(&str, std::path::PathBuf)> = vec![
        (t(lang, "Dữ liệu app", "App data"), model::data_dir()),
        (t(lang, "Thư mục lõi", "Core folder"), std::path::PathBuf::from(core_dir)),
        (t(lang, "Log phiên", "Session logs"), model::logs_dir()),
        (t(lang, "Desktop", "Desktop"), model::desktop_dir()),
        (t(lang, "Videos", "Videos"), model::videos_dir()),
    ];

    card(ui, |ui| {
        ui.label(RichText::new(t(lang, "Đường dẫn", "Paths")).strong().size(15.0));
        ui.add_space(6.0);
        for (name, path) in &rows {
            ui.horizontal(|ui| {
                ui.label(RichText::new(*name).size(12.5).color(p.muted));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ghost(ui, t(lang, "Mở", "Open")).clicked() {
                        shortcut::open_in_explorer(path);
                    }
                });
            });
            ui.add(
                egui::Label::new(
                    RichText::new(path.to_string_lossy().to_string())
                        .monospace()
                        .size(12.0)
                        .color(p.text),
                )
                .wrap(),
            );
            ui.add_space(8.0);
        }
    });
}

fn mcp_card(ui: &mut Ui, st: &mut AppState) {    let lang = st.lang();
    let p = st.pal();
    let api = st.api.clone();
    let enabled = st.data.settings.api_enabled;
    let ctx = ui.ctx().clone();
    let mut toggle: Option<bool> = None;

    card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("MCP").strong().size(15.0));
            if !enabled {
                pill(ui, t(lang, "đang tắt", "disabled"), p.muted, false);
            } else if let Some(a) = &api {
                pill(
                    ui,
                    &format!("{} :{}", t(lang, "đang chạy", "running"), a.port),
                    p.success,
                    true,
                );
            } else {
                pill(ui, t(lang, "không khởi động được", "failed to start"), p.danger, true);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut on = enabled;
                if ui
                    .checkbox(&mut on, t(lang, "Bật MCP/API", "Enable MCP/API"))
                    .changed()
                {
                    toggle = Some(on);
                }
            });
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new(t(
                lang,
                "Điều khiển app từ Claude Desktop, OpenCode hoặc bất kỳ MCP client nào — qua cầu stdio (Node) hoặc HTTP nội bộ.",
                "Control the app from Claude Desktop, OpenCode or any MCP client — via the Node stdio bridge or the local HTTP endpoint.",
            ))
            .size(12.5)
            .color(p.muted),
        );
        ui.add_space(6.0);

        if let Some(a) = &api {
            ui.horizontal(|ui| {
                ui.label(RichText::new("HTTP").size(12.0).color(p.muted));
                ui.label(
                    RichText::new(format!("http://127.0.0.1:{}/mcp", a.port))
                        .monospace()
                        .size(12.0),
                );
                if ui.small_button(t(lang, "Sao chép", "Copy")).clicked() {
                    ui.ctx().copy_text(format!("http://127.0.0.1:{}/mcp", a.port));
                }
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new("Token").size(12.0).color(p.muted));
                ui.label(
                    RichText::new(util::truncate_middle(&a.token, 30))
                        .monospace()
                        .size(12.0),
                );
                if ui.small_button(t(lang, "Sao chép", "Copy")).clicked() {
                    ui.ctx().copy_text(a.token.clone());
                }
            });
        }
        if let Some(b) = &st.bridge_path {
            ui.horizontal(|ui| {
                ui.label(RichText::new(t(lang, "Cầu stdio", "Stdio bridge")).size(12.0).color(p.muted));
                ui.label(
                    RichText::new(util::truncate_middle(&b.to_string_lossy(), 68))
                        .monospace()
                        .size(12.0),
                )
                .on_hover_text(b.to_string_lossy().to_string());
            });
        }

        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            if ui.button(t(lang, "Sao chép config OpenCode", "Copy OpenCode config")).clicked() {
                ui.ctx().copy_text(st.mcp_config_json());
            }
            if ui.button(t(lang, "Sao chép config Claude", "Copy Claude config")).clicked() {
                let bridge = st
                    .bridge_path
                    .as_ref()
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_default();
                let cfg = serde_json::json!({
                    "mcpServers": {
                        "scrcpy-studio": { "command": "node", "args": [bridge] }
                    }
                });
                ui.ctx().copy_text(serde_json::to_string_pretty(&cfg).unwrap_or_default());
            }
            if ui.button(t(lang, "Mở api.json", "Open api.json")).clicked() {
                let _ = std::process::Command::new("notepad.exe")
                    .arg(crate::api::api_file())
                    .spawn();
            }
        });
        ui.add_space(4.0);
        small(
            ui,
            t(
                lang,
                "Token đổi mỗi lần mở app; cầu stdio tự đọc api.json. API chỉ nghe trên 127.0.0.1.",
                "The token rotates on every launch; the stdio bridge reads api.json. The API only listens on 127.0.0.1.",
            ),
        );
    });
    st.clear_debug_scroll("settings");

    if let Some(on) = toggle {
        st.set_api_enabled(on, &ctx);
    }
}
