use crate::app::{AppState, EditorState, Tab};
use crate::i18n::{t, ts};
use crate::model::Mode;
use crate::ui_kit::{avatar, empty_state, ghost, hsep, icon_button, muted, page_header, Icon, Palette};
use egui::{vec2, Align, CornerRadius, Layout, RichText, Stroke, TextEdit, Ui};

const ROW_LIMIT: usize = 400;
const ACTION_COL: f32 = 330.0;

pub fn show(ui: &mut egui::Ui, st: &mut AppState, ctx: &egui::Context) {
    let lang = st.lang();
    let p = st.pal();

    let ready: Vec<(String, String)> = st
        .devices
        .iter()
        .filter(|d| d.is_ready())
        .map(|d| (d.serial.clone(), d.title()))
        .collect();
    let current = st.device_sel.clone().filter(|s| ready.iter().any(|(r, _)| r == s));

    let mut picked: Option<String> = None;
    let mut reload = false;
    let mut filter = st.ui.apps_filter.clone();
    let subtitle = match &current {
        Some(s) => ready
            .iter()
            .find(|(r, _)| r == s)
            .map(|(_, title)| title.clone())
            .unwrap_or_else(|| s.clone()),
        None => t(lang, "chọn máy để đọc danh sách ứng dụng", "pick a device to read its apps").to_string(),
    };

    page_header(ui, t(lang, "Ứng dụng", "Apps"), &subtitle, |ui| {
        let search_w = ui.available_width().clamp(150.0, 240.0);
        ui.add_sized(
            vec2(search_w, 26.0),
            TextEdit::singleline(&mut filter).hint_text(t(lang, "Tìm ứng dụng…", "Search apps…")),
        );
        if icon_button(ui, Icon::Refresh, t(lang, "Tải lại danh sách", "Reload list")).clicked() {
            reload = true;
        }
        let selected_text = current
            .as_ref()
            .and_then(|s| ready.iter().find(|(r, _)| r == s))
            .map(|(_, title)| title.clone())
            .unwrap_or_else(|| t(lang, "Chọn thiết bị", "Pick a device").to_string());
        egui::ComboBox::from_id_salt("apps_device")
            .width(180.0)
            .selected_text(RichText::new(selected_text).size(13.0))
            .show_ui(ui, |ui| {
                if ready.is_empty() {
                    muted(ui, t(lang, "Không có thiết bị sẵn sàng", "No ready device"));
                }
                for (serial, title) in &ready {
                    let selected = current.as_deref() == Some(serial.as_str());
                    if ui.selectable_label(selected, title).clicked() {
                        picked = Some(serial.clone());
                    }
                }
            });
    });

    if let Some(serial) = picked {
        st.device_sel = Some(serial);
    }
    st.ui.apps_filter = filter;

    let chosen = st.device_sel.clone().filter(|s| ready.iter().any(|(r, _)| r == s));
    let Some(serial) = chosen else {
        let go = empty_state(
            ui,
            t(lang, "Chọn thiết bị để xem ứng dụng", "Pick a device to see its apps"),
            t(
                lang,
                "Danh sách ứng dụng đọc từ máy đang kết nối. Chọn một máy ở tab Thiết bị trước.",
                "The app list is read from the connected phone. Pick a phone in the Devices tab first.",
            ),
            Some(t(lang, "Sang tab Thiết bị", "Go to Devices")),
        );
        if go {
            st.tab = Tab::Devices;
        }
        return;
    };

    if st.adb.is_none() {
        let go = empty_state(
            ui,
            t(lang, "Chưa tìm thấy adb", "adb not found"),
            t(
                lang,
                "Cần adb để đọc danh sách ứng dụng. Cài lõi scrcpy trong tab Lõi.",
                "adb is required to read the app list. Install a scrcpy core in the Core tab.",
            ),
            Some(t(lang, "Mở tab Lõi", "Open Core tab")),
        );
        if go {
            st.tab = Tab::Core;
        }
        return;
    }

    st.load_apps(&serial, reload, ctx);
    ui.add_space(10.0);

    let query = st.ui.apps_filter.trim().to_string();
    let needle = query.to_lowercase();

    let mut launch: Option<(String, String, bool)> = None;
    let mut edit_app: Option<(String, String)> = None;
    let mut retry = false;

    if let Some(cache) = st.apps.get(&serial) {
        if let Some(err) = cache.error.clone() {
            egui::Frame::default()
                .fill(p.danger.gamma_multiply(0.10))
                .stroke(Stroke::new(1.0, p.danger.gamma_multiply(0.45)))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(egui::Margin::same(12))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let left = (ui.available_width() - 110.0).max(160.0);
                        ui.allocate_ui_with_layout(vec2(left, 40.0), Layout::top_down(Align::Min), |ui| {
                            ui.label(
                                RichText::new(t(lang, "Không đọc được danh sách ứng dụng", "Could not read the app list"))
                                    .strong()
                                    .size(13.5),
                            );
                            ui.add(
                                egui::Label::new(RichText::new(err.as_str()).size(12.0).color(p.muted))
                                    .truncate()
                                    .selectable(false),
                            );
                        });
                        ui.allocate_ui_with_layout(
                            vec2(ui.available_width(), 30.0),
                            Layout::right_to_left(Align::Center),
                            |ui| {
                                if ghost(ui, t(lang, "Thử lại", "Try again")).clicked() {
                                    retry = true;
                                }
                            },
                        );
                    });
                });
            ui.add_space(10.0);
        }

        if cache.loading && cache.apps.is_empty() && cache.error.is_none() {
            ui.horizontal(|ui| {
                ui.spinner();
                muted(ui, t(lang, "Đang lấy danh sách ứng dụng…", "Reading the app list…"));
            });
            ui.add_space(8.0);
        }

        if cache.apps.is_empty() && !cache.loading && cache.error.is_none() {
            muted(
                ui,
                t(
                    lang,
                    "Thiết bị này chưa có ứng dụng bên thứ ba nào. Cài ứng dụng trên máy rồi bấm Tải lại.",
                    "This phone has no third-party apps yet. Install one on the phone, then press Reload.",
                ),
            );
        }

        if !cache.apps.is_empty() {
            let recent: Vec<(String, String)> = st
                .data
                .recent_apps
                .get(&serial)
                .map(|list| {
                    list.iter()
                        .take(5)
                        .map(|pkg| {
                            let label = cache
                                .apps
                                .iter()
                                .find(|a| &a.package == pkg)
                                .map(|a| if a.label.trim().is_empty() { a.package.clone() } else { a.label.clone() })
                                .unwrap_or_else(|| pkg.clone());
                            (pkg.clone(), label)
                        })
                        .collect()
                })
                .unwrap_or_default();

            if !recent.is_empty() {
                ui.label(
                    RichText::new(t(lang, "Dùng gần đây", "Recently used"))
                        .size(12.5)
                        .color(p.muted),
                );
                ui.add_space(2.0);
                ui.horizontal_wrapped(|ui| {
                    for (pkg, label) in &recent {
                        if chip(ui, &short_label(label), &p).clicked() {
                            launch = Some((pkg.clone(), label.clone(), false));
                        }
                    }
                });
                ui.add_space(8.0);
                hsep(ui);
                ui.add_space(2.0);
            }

            let mut shown = 0usize;
            let mut skipped = 0usize;
            let mut first = true;

            let mut apps_sa = egui::ScrollArea::vertical()
                .id_salt("apps_list")
                .auto_shrink([false, false]);
            if let Some(off) = st.debug_scroll("apps") {
                apps_sa = apps_sa.vertical_scroll_offset(off);
            }
            apps_sa.show(ui, |ui| {
                    for app in &cache.apps {
                        if !needle.is_empty() {
                            let hit = app.label.to_lowercase().contains(needle.as_str())
                                || app.package.to_lowercase().contains(needle.as_str());
                            if !hit {
                                continue;
                            }
                        }
                        if shown >= ROW_LIMIT {
                            skipped += 1;
                            continue;
                        }
                        shown += 1;

                        if !first {
                            hsep(ui);
                        }
                        first = false;

                        let label = if app.label.trim().is_empty() {
                            app.package.clone()
                        } else {
                            app.label.clone()
                        };
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            let seed = shown;
                            avatar(ui, &label, 30.0, seed);
                            ui.add_space(2.0);
                            let left = (ui.available_width() - ACTION_COL).max(120.0);
                            ui.allocate_ui_with_layout(vec2(left, 38.0), Layout::top_down(Align::Min), |ui| {
                                ui.spacing_mut().item_spacing.y = 1.0;
                                ui.add(
                                    egui::Label::new(RichText::new(&label).strong().size(13.5))
                                        .truncate()
                                        .selectable(false),
                                );
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&app.package).monospace().size(11.5).color(p.muted),
                                    )
                                    .truncate()
                                    .selectable(false),
                                );
                            });
                            ui.allocate_ui_with_layout(
                                vec2(ui.available_width(), 38.0),
                                Layout::right_to_left(Align::Center),
                                |ui| {
                                    if ghost(ui, t(lang, "Tuỳ chỉnh", "Customize")).clicked() {
                                        edit_app = Some((app.package.clone(), label.clone()));
                                    }
                                    if ghost(ui, t(lang, "Màn hình ảo", "Virtual display")).clicked() {
                                        launch = Some((app.package.clone(), label.clone(), true));
                                    }
                                    if ghost(ui, t(lang, "Mở", "Open")).clicked() {
                                        launch = Some((app.package.clone(), label.clone(), false));
                                    }
                                },
                            );
                        });
                        ui.add_space(4.0);
                    }

                    if skipped > 0 {
                        ui.add_space(8.0);
                        muted(
                            ui,
                            ts(
                                lang,
                                format!("… và {skipped} ứng dụng nữa. Dùng ô tìm để thu hẹp."),
                                format!("… and {skipped} more apps. Use the search box to narrow down."),
                            ),
                        );
                    }
                });

            st.clear_debug_scroll("apps");
            if shown == 0 && !needle.is_empty() {
                ui.add_space(10.0);
                muted(
                    ui,
                    ts(
                        lang,
                        format!("Không tìm thấy ứng dụng khớp \"{query}\"."),
                        format!("No app matches \"{query}\"."),
                    ),
                );
            }
        }
    } else {
        ui.horizontal(|ui| {
            ui.spinner();
            muted(ui, t(lang, "Đang lấy danh sách ứng dụng…", "Reading the app list…"));
        });
    }

    if retry {
        st.load_apps(&serial, true, ctx);
    }

    if let Some((pkg, label)) = edit_app {
        let mut cfg = st.new_instance_cfg(Mode::App);
        cfg.device = serial.clone();
        cfg.app_pkg = pkg;
        cfg.name = format!("{} · {}", t(lang, "Ứng dụng", "App"), label);
        st.ui.editor = Some(EditorState::new(cfg, true));
    }

    if let Some((pkg, label, new_display)) = launch {
        st.quick_launch_app(&serial, &pkg, &label, new_display, ctx);
    }
}

fn short_label(label: &str) -> String {
    const MAX: usize = 26;
    if label.chars().count() <= MAX {
        label.to_string()
    } else {
        let mut s: String = label.chars().take(MAX).collect();
        s.push('…');
        s
    }
}

fn chip(ui: &mut Ui, text: &str, p: &Palette) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).size(12.0).color(p.text))
            .fill(p.surface_hi)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(CornerRadius::same(20))
            .min_size(vec2(0.0, 24.0)),
    )
}
