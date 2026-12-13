use crate::app::AppState;
use crate::i18n::t;
use crate::model::{InstanceCfg, Mode};
use crate::options;
use crate::ui_kit::{self, icon_button, icon_label_button, icon_tile, page_header, palette, Icon};
use crate::util;
use egui::RichText;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Act {
    Run,
    Stop,
    Restart,
    Edit,
    Duplicate,
    Logs,
    Shortcut,
    Delete,
}

pub fn show(ui: &mut egui::Ui, st: &mut AppState, ctx: &egui::Context) {
    let lang = st.lang();
    let p = palette(ui_kit::theme_of(ui));
    let running = st.running.len();
    let total = st.data.instances.len();

    page_header(
        ui,
        t(lang, "Phiên", "Instances"),
        &format!(
            "{} {} · {} {} · {}",
            running,
            t(lang, "đang chạy", "running"),
            total,
            t(lang, "tổng", "total"),
            t(lang, "mỗi phiên là một tiến trình scrcpy độc lập", "each instance is an independent scrcpy process")
        ),
        |ui| {
            egui::ComboBox::from_id_salt("new-instance")
                .selected_text(t(lang, "+ Phiên mới", "+ New instance"))
                .width(160.0)
                .show_ui(ui, |ui| {
                    for m in Mode::ALL {
                        if ui.selectable_label(false, m.label(lang)).clicked() {
                            st.open_new_instance(m);
                        }
                    }
                });
            if !st.running.is_empty() {
                if icon_label_button(ui, Icon::Stop, t(lang, "Dừng tất cả", "Stop all"), false).clicked() {
                    st.stop_all();
                }
            }
            let stopped: Vec<String> = st
                .data
                .instances
                .iter()
                .filter(|c| !st.running.contains_key(&c.id))
                .map(|c| c.id.clone())
                .collect();
            if !stopped.is_empty() {
                if icon_label_button(ui, Icon::Play, t(lang, "Chạy tất cả", "Start all"), false).clicked() {
                    for id in stopped {
                        st.launch_instance(&id, ctx);
                    }
                }
            }
        },
    );

    if st.active_core().is_none() {
        egui::Frame::default()
            .fill(p.warn.gamma_multiply(0.10))
            .stroke(egui::Stroke::new(1.0, p.warn.gamma_multiply(0.4)))
            .corner_radius(egui::CornerRadius::same(9))
            .inner_margin(egui::Margin::symmetric(12, 9))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui_kit::status_dot(ui, p.warn, 9.0);
                    ui.label(
                        RichText::new(t(
                            lang,
                            "Chưa có lõi scrcpy — phiên sẽ không chạy được.",
                            "No scrcpy core yet — instances cannot run.",
                        ))
                        .size(12.5),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button(t(lang, "Tải lõi", "Get core")).clicked() {
                            st.tab = crate::app::Tab::Core;
                        }
                    });
                });
            });
        ui.add_space(10.0);
    }

    if st.data.instances.is_empty() {
        if ui_kit::empty_state(
            ui,
            t(lang, "Chưa có phiên nào", "No instances yet"),
            t(
                lang,
                "Tạo một phiên để bắt đầu: gương màn hình, màn hình ảo, camera, mở app, ghi hình hoặc OTG. Mỗi phiên chạy song song và có log riêng.",
                "Create an instance to start: mirror, virtual display, camera, app launch, recording or OTG. Instances run in parallel with their own log.",
            ),
            Some(t(lang, "Tạo phiên đầu tiên", "Create the first instance")),
        ) {
            st.open_new_instance(Mode::Mirror);
        }
        return;
    }

    let list: Vec<InstanceCfg> = st.data.instances.clone();
    let mut sa = egui::ScrollArea::vertical()
        .id_salt("instances-scroll")
        .auto_shrink([false, false]);
    if let Some(off) = st.debug_scroll("instances") {
        sa = sa.vertical_scroll_offset(off);
    }
    sa.show(ui, |ui| {
            for cfg in list {
                let mut act: Option<Act> = None;
                let is_running = st.running.contains_key(&cfg.id);
                let exit = st.exits.get(&cfg.id);
                let device_missing = !cfg.device.is_empty()
                    && !st.devices.iter().any(|d| d.serial == cfg.device && d.is_ready());
                let status_color = if is_running {
                    p.success
                } else if let Some(e) = exit {
                    if e.code == Some(0) && e.err.is_none() {
                        p.muted
                    } else {
                        p.danger
                    }
                } else {
                    p.muted
                };

                ui_kit::card(ui, |ui| {
                    ui.horizontal(|ui| {
                        icon_tile(ui, ui_kit::mode_icon(cfg.mode), 40.0, p.accent);
                        ui.add_space(2.0);
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(cfg.display_name()).size(15.5).strong());
                                ui_kit::pill(ui, cfg.mode.label(lang), p.accent, true);
                                if cfg.auto_start {
                                    ui_kit::pill(ui, t(lang, "tự chạy", "auto"), p.muted, false);
                                }
                                if device_missing {
                                    ui_kit::pill(ui, t(lang, "máy chưa kết nối", "device offline"), p.warn, true);
                                }
                                if cfg.record && cfg.mode != Mode::RecordOnly {
                                    ui_kit::pill(ui, t(lang, "ghi hình", "recording"), p.accent, false);
                                }
                            });
                            ui.add_space(1.0);
                            ui.horizontal(|ui| {
                                let dev_label = if cfg.device.is_empty() {
                                    t(lang, "Thiết bị: tự chọn khi chạy", "Device: auto-pick").to_string()
                                } else {
                                    st.device_name(&cfg.device)
                                };
                                ui.label(RichText::new(dev_label).size(12.0).color(p.muted));
                                if !cfg.shortcut_path.is_empty() {
                                    ui.label(RichText::new("·").size(11.0).color(p.muted));
                                    ui.label(
                                        RichText::new(t(lang, "có shortcut", "shortcut"))
                                            .size(12.0)
                                            .color(p.muted),
                                    );
                                }
                            });
                        });

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if is_running {
                                if icon_label_button(ui, Icon::Stop, t(lang, "Dừng", "Stop"), false).clicked() {
                                    act = Some(Act::Stop);
                                }
                                if icon_button(ui, Icon::Restart, t(lang, "Khởi động lại", "Restart")).clicked() {
                                    act = Some(Act::Restart);
                                }
                            } else if icon_label_button(ui, Icon::Play, t(lang, "Chạy", "Run"), true).clicked() {
                                act = Some(Act::Run);
                            }
                            if icon_button(ui, Icon::Trash, t(lang, "Xoá phiên", "Delete instance")).clicked() {
                                act = Some(Act::Delete);
                            }
                            if icon_button(ui, Icon::Shortcut, t(lang, "Tạo shortcut Desktop", "Create desktop shortcut")).clicked() {
                                act = Some(Act::Shortcut);
                            }
                            if icon_button(ui, Icon::Log, t(lang, "Nhật ký", "Log")).clicked() {
                                act = Some(Act::Logs);
                            }
                            if icon_button(ui, Icon::Copy, t(lang, "Nhân bản", "Duplicate")).clicked() {
                                act = Some(Act::Duplicate);
                            }
                            if icon_button(ui, Icon::Settings, t(lang, "Chỉnh sửa", "Edit")).clicked() {
                                act = Some(Act::Edit);
                            }
                            let status = if let Some(r) = st.running.get(&cfg.id) {
                                format!(
                                    "{} · {}",
                                    t(lang, "đang chạy", "running"),
                                    util::fmt_uptime(r.started.elapsed().as_secs())
                                )
                            } else if let Some(e) = exit {
                                match (e.code, &e.err) {
                                    (Some(0), None) => t(lang, "đã dừng", "stopped").to_string(),
                                    (Some(c), _) => format!("{} ({c})", t(lang, "lỗi", "error")),
                                    (None, Some(_)) => t(lang, "lỗi", "error").to_string(),
                                    _ => t(lang, "đã dừng", "stopped").to_string(),
                                }
                            } else {
                                t(lang, "chưa chạy", "not running").to_string()
                            };
                            let resp = ui.label(RichText::new(status).size(11.5).color(status_color));
                            if let Some(e) = exit {
                                if let Some(err) = &e.err {
                                    resp.on_hover_text(err);
                                }
                            }
                        });
                    });

                    ui.add_space(2.0);
                    let exe = st
                        .active_core_exe()
                        .unwrap_or_else(|| std::path::PathBuf::from("scrcpy.exe"));
                    let built = options::build(&cfg, st.help.as_ref(), &exe, None);
                    let detail_id = ui.make_persistent_id(("instance-detail", cfg.id.clone()));
                    egui::CollapsingHeader::new(
                        RichText::new(t(lang, "Chi tiết & lệnh chạy", "Details & command"))
                            .size(11.5)
                            .color(p.muted),
                    )
                    .id_salt(detail_id)
                    .show(ui, |ui| {
                        ui.add(
                            egui::Label::new(RichText::new(&built.command).monospace().size(11.5))
                                .wrap()
                                .selectable(true),
                        );
                        ui.horizontal(|ui| {
                            if ui.small_button(t(lang, "Sao chép lệnh", "Copy command")).clicked() {
                                ui.ctx().copy_text(built.command.clone());
                            }
                            if !cfg.shortcut_path.is_empty() {
                                ui_kit::small(ui, util::truncate_middle(&cfg.shortcut_path, 70));
                            }
                        });
                        for w in &built.warnings {
                            ui.label(RichText::new(w).size(11.5).color(p.warn));
                        }
                        if let Some(e) = exit {
                            if let Some(err) = &e.err {
                                ui.label(RichText::new(err).size(11.5).color(p.danger));
                            }
                        }
                    });
                });
                ui.add_space(8.0);

                match act {
                    Some(Act::Run) => st.launch_instance(&cfg.id, ctx),
                    Some(Act::Stop) => st.stop_instance(&cfg.id),
                    Some(Act::Restart) => st.restart_instance(&cfg.id, ctx),
                    Some(Act::Edit) => st.open_edit_instance(&cfg.id),
                    Some(Act::Duplicate) => st.duplicate_instance(&cfg.id),
                    Some(Act::Logs) => st.ui.logs_view = Some(cfg.id.clone()),
                    Some(Act::Shortcut) => st.create_shortcut(&cfg.id, false),
                    Some(Act::Delete) => st.ui.confirm_delete = Some(cfg.id.clone()),
                    None => {}
                }
            }
        });
    st.clear_debug_scroll("instances");
}
