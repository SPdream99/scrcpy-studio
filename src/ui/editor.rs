use crate::app::AppState;
use crate::i18n::t;
use crate::model::{InstanceCfg, Mode};
use crate::ui::widgets;
use crate::ui_kit::{self, ghost, primary};
use egui::RichText;

pub fn show(st: &mut AppState, ctx: &egui::Context) {
    let Some(mut ed) = st.ui.editor.take() else { return };
    let lang = st.lang();
    let p = st.pal();
    let title = if ed.is_new {
        t(lang, "Phiên mới", "New instance").to_string()
    } else {
        format!("{} · {}", t(lang, "Sửa phiên", "Edit instance"), ed.cfg.display_name())
    };
    let mut keep_open = true;
    let mut cancel = false;
    let mut save: Option<bool> = None;
    let editor_scroll = st.debug_scroll("editor");
    let screen = ctx.screen_rect();
    let max_w = (screen.width() - 56.0).max(640.0);
    let max_h = (screen.height() - 56.0).max(420.0);
    let win_w = max_w.min(1060.0);
    let win_h = max_h.min(700.0);

    // Modal backdrop: dims the app and swallows clicks behind the editor.
    let screen = ctx.screen_rect();
    egui::Area::new(egui::Id::new("editor-backdrop"))
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            ui.allocate_exact_size(screen.size(), egui::Sense::click());
            ui.painter().rect_filled(screen, 0.0, egui::Color32::from_black_alpha(120));
        });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        cancel = true;
    }

    egui::Window::new(title.clone())
        .id(egui::Id::new("editor-window"))
        .collapsible(false)
        .resizable(true)
        .default_size([win_w, win_h])
        .default_pos(screen.center() - egui::vec2(win_w, win_h) * 0.5)
        .max_width(max_w)
        .max_height(max_h)
        .min_width(760.0)
        .min_height(380.0)
        .constrain(true)
        .open(&mut keep_open)
        .show(ctx, |ui| {
            let mut esa = egui::ScrollArea::vertical()
                .id_salt("editor-scroll")
                .auto_shrink([false, false])
                .max_height((ui.available_height() - 46.0).max(120.0));
            if let Some(off) = editor_scroll {
                esa = esa.vertical_scroll_offset(off);
            }
            esa.show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(t(lang, "Tên phiên", "Name"));
                        ui.add(
                            egui::TextEdit::singleline(&mut ed.cfg.name)
                                .desired_width(340.0)
                                .hint_text(t(lang, "Ví dụ: Điện thoại chính", "e.g. Main phone")),
                        );
                        ui.add_space(8.0);
                        if ui
                            .checkbox(&mut ed.cfg.auto_start, t(lang, "Tự chạy khi mở app", "Auto-start with app"))
                            .changed()
                        {
                            // value lives in cfg, committed on save
                        }
                        if !ed.cfg.shortcut_path.is_empty() {
                            ui_kit::small(ui, format!("{} ✓", t(lang, "Shortcut", "Shortcut")));
                        }
                    });

                    ui_kit::section(ui, t(lang, "Chế độ", "Mode"));
                    widgets::mode_picker(ui, &mut ed.cfg, lang);

                    ui_kit::section(ui, t(lang, "Thiết bị", "Device"));
                    widgets::device_picker(ui, st, &mut ed.cfg);

                    match ed.cfg.mode {
                        Mode::Otg | Mode::RecordOnly => {}
                        _ => {
                            egui::CollapsingHeader::new(t(lang, "Mở ứng dụng khi bắt đầu", "Start an app"))
                                .id_salt("app-section")
                                .default_open(matches!(ed.cfg.mode, Mode::App))
                                .show(ui, |ui| {
                                    widgets::app_picker(ui, st, &mut ed.cfg);
                                });
                        }
                    }

                    ui_kit::section(ui, t(lang, "Tuỳ chọn chính", "Main options"));
                    match st.help.clone() {
                        Some(spec) => {
                            let mode_now = ed.cfg.mode;
                            if ed.cfg.mode == Mode::NewDisplay {
                                if let Some(s) = spec.get("new-display") {
                                    ui.horizontal(|ui| {
                                        let resp = ui.label(RichText::new(t(
                                            lang,
                                            "Kích thước màn hình ảo",
                                            "Virtual display size",
                                        ))
                                        .size(13.0));
                                        let _ = resp.on_hover_text(s.desc.clone());
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                widgets::option_control(ui, &mut ed.cfg, s, "new-display");
                                            },
                                        );
                                    });
                                }
                            }
                            widgets::basic_section(ui, &mut ed.cfg, &spec, mode_now, lang);
                            if spec.supports("flex-display") && ed.cfg.mode == Mode::NewDisplay {
                                ui_kit::small(
                                    ui,
                                    t(
                                        lang,
                                        "Màn hình ảo dùng chung cửa sổ với phiên này; đóng phiên sẽ huỷ màn hình ảo.",
                                        "The virtual display lives inside this session; closing it destroys the display.",
                                    ),
                                );
                            }
                        }
                        None => {
                            ui_kit::small(
                                ui,
                                t(lang, "Đang đọc đặc tả lõi scrcpy…", "Reading scrcpy core options…"),
                            );
                        }
                    }

                    ui_kit::section(ui, t(lang, "Ghi hình", "Recording"));
                    widgets::record_section(ui, st, &mut ed.cfg);

                    if let Some(spec) = st.help.clone() {
                        ui.add_space(4.0);
                        egui::CollapsingHeader::new(format!(
                            "{} ({})",
                            t(lang, "Tuỳ chọn nâng cao — toàn bộ lõi", "Advanced — every core option"),
                            spec.options.len()
                        ))
                        .id_salt("advanced-section")
                        .default_open(ed.advanced_open)
                        .show(ui, |ui| {
                            ed.advanced_open = true;
                            widgets::advanced_section(ui, &mut ed.cfg, &spec, lang, &mut ed.adv_search);
                        });
                    }

                    ui_kit::section(ui, t(lang, "Tham số thêm", "Extra arguments"));
                    ui.add(
                        egui::TextEdit::multiline(&mut ed.cfg.extra_args)
                            .desired_rows(2)
                            .desired_width(f32::INFINITY)
                            .hint_text("--flag=value …"),
                    );
                    ui_kit::small(
                        ui,
                        t(
                            lang,
                            "Dùng cho cờ mới chưa có trong lõi đang chọn. Đặt trong nháy kép nếu có dấu cách.",
                            "For flags not exposed by the selected core yet. Quote values containing spaces.",
                        ),
                    );

                    ui_kit::section(ui, t(lang, "Xem trước", "Preview"));
                    let built = widgets::command_preview(ui, st, &ed.cfg);
                    let _ = built;
                });

            ui_kit::hsep(ui);
            ui.horizontal(|ui| {
                if primary(ui, t(lang, "Lưu & chạy", "Save & run")).clicked() {
                    save = Some(true);
                }
                if ghost(ui, t(lang, "Lưu", "Save")).clicked() {
                    save = Some(false);
                }
                if ghost(ui, t(lang, "Huỷ", "Cancel")).clicked() {
                    cancel = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if !ed.cfg.device.is_empty() {
                        ui_kit::small(ui, format!("{}: {}", t(lang, "Thiết bị", "Device"), st.device_name(&ed.cfg.device)));
                    }
                });
            });
            let _ = &p;
        });

    if cancel {
        keep_open = false;
    }
    st.clear_debug_scroll("editor");

    match save {
        Some(run) => {
            if run {
                if let Err(msg) = validate(&ed.cfg, lang) {
                    st.toast_err(msg);
                    st.ui.editor = Some(ed);
                    return;
                }
            }
            st.ui.editor = Some(ed);
            st.commit_editor(run);
        }
        None => {
            if keep_open {
                st.ui.editor = Some(ed);
            }
        }
    }
}

fn validate(cfg: &InstanceCfg, lang: crate::model::Lang) -> Result<(), String> {
    if cfg.mode != Mode::Otg && cfg.device.trim().is_empty() {
        return Err(t(
            lang,
            "Chưa có thiết bị. Cắm điện thoại và bật gỡ lỗi USB, hoặc nhập serial.",
            "No device. Connect a phone with USB debugging, or type a serial.",
        )
        .into());
    }
    if cfg.mode == Mode::App && cfg.app_pkg.trim().is_empty() {
        return Err(t(
            lang,
            "Chế độ \"Mở ứng dụng\" cần một package. Chọn app hoặc nhập package.",
            "The \"Start app\" mode needs a package. Pick an app or type its package.",
        )
        .into());
    }
    Ok(())
}
