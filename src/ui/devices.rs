use crate::app::{AppState, Tab};
use crate::i18n::t;
use crate::model::{Lang, Mode};
use crate::ui_kit::{
    card, empty_state, ghost, hsep, icon, icon_button, icon_label_button, icon_tile, kv, muted, page_header, pill, primary,
    section, status_dot, Icon, Palette,
};
use egui::{vec2, Align, Color32, CornerRadius, Layout, Rect, RichText, Sense, Stroke, Ui, UiBuilder};

/// A device row copied out of `AppState`, so the list can be drawn without
/// holding a borrow while the selection changes.
struct Row {
    serial: String,
    title: String,
    state: String,
    ready: bool,
}

/// One saved session bound to the selected device.
struct SessionRow {
    id: String,
    name: String,
    mode: String,
    running: bool,
    exit: Option<Option<i32>>,
}

pub fn show(ui: &mut egui::Ui, st: &mut AppState, ctx: &egui::Context) {
    let lang = st.lang();
    let p = st.pal();
    let rows = collect_rows(st);
    let ready: Vec<String> = rows.iter().filter(|r| r.ready).map(|r| r.serial.clone()).collect();

    let subtitle = format!(
        "{} {} · {}",
        rows.len(),
        t(lang, "máy", "devices"),
        t(lang, "adb sẵn sàng", "adb ready")
    );
    page_header(ui, t(lang, "Thiết bị", "Devices"), &subtitle, |ui| {
        if ready.len() >= 2 {
            if icon_label_button(ui, Icon::Devices, t(lang, "Gương tất cả", "Mirror all"), true).clicked() {
                for serial in &ready {
                    st.quick_launch_device(serial, Mode::Mirror, ctx);
                }
            }
        }
        if icon_button(ui, Icon::Wireless, t(lang, "Kết nối không dây", "Wireless connection")).clicked() {
            st.ui.wireless_open = true;
        }
        if icon_button(ui, Icon::Refresh, t(lang, "Làm mới", "Refresh")).clicked() {
            st.refresh_devices(ctx);
        }
    });

    if st.adb.is_none() {
        let open_core = empty_state(
            ui,
            t(lang, "Chưa tìm thấy adb", "adb not found"),
            t(
                lang,
                "Cài lõi scrcpy ở tab Lõi để có adb, hoặc trỏ tới adb.exe trong Cài đặt. Không có adb thì không thấy thiết bị nào.",
                "Install a scrcpy core in the Core tab to get adb, or point to adb.exe in Settings. Without adb no device can be seen.",
            ),
            Some(t(lang, "Mở tab Lõi", "Open Core tab")),
        );
        if open_core {
            st.tab = Tab::Core;
        }
        return;
    }

    if let Some(err) = st.adb_err.clone() {
        let mut retry = false;
        egui::Frame::default()
            .fill(p.danger.gamma_multiply(0.10))
            .stroke(Stroke::new(1.0, p.danger.gamma_multiply(0.45)))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let left = (ui.available_width() - 110.0).max(160.0);
                    ui.allocate_ui_with_layout(vec2(left, 40.0), Layout::top_down(Align::Min), |ui| {
                        ui.label(RichText::new(t(lang, "adb trả về lỗi", "adb returned an error")).strong().size(13.5));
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
        ui.add_space(12.0);
        if retry {
            st.adb_err = None;
            st.refresh_devices(ctx);
        }
    }

    if rows.is_empty() {
        if empty_state(
            ui,
            t(lang, "Chưa có thiết bị", "No devices"),
            t(
                lang,
                "Bật USB debugging trên điện thoại rồi cắm cáp. Hộp thoại cho phép gỡ lỗi sẽ hiện trên máy — bấm Cho phép.",
                "Turn on USB debugging on the phone and plug the cable. An allow-debugging dialog appears on the phone — tap Allow.",
            ),
            Some(t(lang, "Kết nối không dây", "Connect over Wi-Fi")),
        ) {
            st.ui.wireless_open = true;
        }
        return;
    }

    let left_w = 340.0_f32.min((ui.available_width() - 260.0).max(220.0));
    let body_h = ui.available_height();
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(vec2(left_w, body_h), Layout::top_down(Align::Min), |ui| {
            device_list(ui, st, &p, lang);
        });
        ui.add_space(16.0);
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), body_h),
            Layout::top_down(Align::Min),
            |ui| {
                let mut sa = egui::ScrollArea::vertical()
                    .id_salt("devices_detail")
                    .auto_shrink([false, false]);
                if let Some(off) = st.debug_scroll("devices_detail") {
                    sa = sa.vertical_scroll_offset(off);
                }
                sa.show(ui, |ui| detail(ui, st, ctx, &p, lang));
                st.clear_debug_scroll("devices_detail");
            },
        );
    });
}

fn collect_rows(st: &AppState) -> Vec<Row> {
    st.devices
        .iter()
        .map(|d| Row {
            serial: d.serial.clone(),
            title: d.title(),
            state: d.state.clone(),
            ready: d.is_ready(),
        })
        .collect()
}

fn state_label(lang: Lang, state: &str) -> String {
    match state {
        "device" => t(lang, "Sẵn sàng", "Ready").to_string(),
        "unauthorized" => t(lang, "Chưa cấp quyền USB", "USB not authorized").to_string(),
        "offline" => t(lang, "Ngoại tuyến", "Offline").to_string(),
        "" => t(lang, "Không rõ", "Unknown").to_string(),
        other => other.to_string(),
    }
}

fn state_color(p: &Palette, state: &str) -> Color32 {
    match state {
        "device" => p.success,
        "unauthorized" => p.warn,
        _ => p.danger,
    }
}

fn transport_label(serial: &str, transport: &str) -> Option<&'static str> {
    let tr = transport.to_ascii_lowercase();
    if tr.contains("usb") {
        Some("USB")
    } else if tr.contains("tcp") || serial.contains(':') {
        Some("Wi-Fi")
    } else {
        None
    }
}

fn device_list(ui: &mut Ui, st: &mut AppState, p: &Palette, lang: Lang) {
    let rows = collect_rows(st);
    let mut pick: Option<String> = None;

    let mut list_sa = egui::ScrollArea::vertical()
        .id_salt("devices_list")
        .auto_shrink([false, false]);
    if let Some(off) = st.debug_scroll("devices") {
        list_sa = list_sa.vertical_scroll_offset(off);
    }
    list_sa
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            for r in &rows {
                let selected = st.device_sel.as_deref() == Some(r.serial.as_str());
                let row = Rect::from_min_size(ui.available_rect_before_wrap().min, vec2(ui.available_width(), 46.0));
                let hovered = ui.rect_contains_pointer(row);

                let bg = if selected {
                    p.accent_soft
                } else if hovered {
                    p.surface_hi
                } else {
                    p.surface
                };
                ui.painter().rect_filled(row, CornerRadius::same(8), bg);
                if selected {
                    let bar = Rect::from_min_size(
                        row.left_top() + vec2(1.0, 9.0),
                        vec2(2.5, (row.height() - 18.0).max(4.0)),
                    );
                    ui.painter().rect_filled(bar, CornerRadius::same(2), p.accent);
                }

                let inner = Rect::from_min_max(
                    row.left_top() + vec2(12.0, 0.0),
                    row.right_bottom() - vec2(12.0, 0.0),
                );
                ui.scope_builder(
                    UiBuilder::new().max_rect(inner).layout(Layout::left_to_right(Align::Center)),
                    |ui| {
                        ui.set_min_height(row.height());
                        status_dot(ui, state_color(p, &r.state), 9.0);
                        ui.add_space(4.0);
                        icon_tile(ui, Icon::Devices, 26.0, p.accent);
                        ui.add_space(2.0);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.add(
                                egui::Label::new(RichText::new(&r.title).strong().size(13.5))
                                    .truncate()
                                    .selectable(false),
                            );
                            ui.add(
                                egui::Label::new(
                                    RichText::new(format!("{} · {}", r.serial, state_label(lang, &r.state)))
                                        .size(11.5)
                                        .color(p.muted),
                                )
                                .truncate()
                                .selectable(false),
                            );
                        });
                    },
                );

                let resp = ui
                    .interact(row, ui.make_persistent_id(("devrow", r.serial.as_str())), Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                if resp.clicked() {
                    pick = Some(r.serial.clone());
                }
            }
        });

    st.clear_debug_scroll("devices");
    if let Some(serial) = pick {
        st.device_sel = Some(serial);
    }
}

fn detail(ui: &mut Ui, st: &mut AppState, ctx: &egui::Context, p: &Palette, lang: Lang) {
    let Some(serial) = st.device_sel.clone() else {
        empty_state(
            ui,
            t(lang, "Chọn một thiết bị", "Pick a device"),
            t(
                lang,
                "Danh sách bên trái là các máy đang kết nối. Chọn một máy để xem thông tin, mở phiên hoặc ghi hình.",
                "The left column lists connected phones. Pick one to see its details, open a session or record.",
            ),
            None,
        );
        return;
    };

    let found = st.devices.iter().find(|d| d.serial == serial).cloned();
    let Some(dev) = found else {
        st.device_sel = None;
        empty_state(
            ui,
            t(lang, "Thiết bị đã ngắt", "Device disconnected"),
            t(
                lang,
                "Máy này không còn trong danh sách. Chọn máy khác hoặc bấm Làm mới.",
                "This phone is no longer in the list. Pick another one or press Refresh.",
            ),
            None,
        );
        return;
    };

    if dev.is_ready() {
        st.request_device_info(&serial, ctx);
    }

    let sessions: Vec<SessionRow> = st
        .data
        .instances
        .iter()
        .filter(|c| c.device == serial)
        .map(|c| SessionRow {
            id: c.id.clone(),
            name: c.display_name(),
            mode: c.mode.label(lang).to_string(),
            running: st.running.contains_key(&c.id),
            exit: st.exits.get(&c.id).map(|e| e.code),
        })
        .collect();

    egui::ScrollArea::vertical()
        .id_salt("device_detail")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(dev.title()).size(19.0).strong());
                pill(ui, &state_label(lang, &dev.state), state_color(p, &dev.state), true);
                if let Some(tr) = transport_label(&dev.serial, &dev.transport) {
                    pill(ui, tr, p.muted, false);
                }
            });
            ui.add_space(2.0);
            ui.add(
                egui::Label::new(RichText::new(&dev.serial).monospace().size(12.0).color(p.muted))
                    .selectable(false),
            );

            ui.add_space(12.0);
            ui.add_enabled_ui(dev.is_ready(), |ui| {
                ui.horizontal_wrapped(|ui| {
                    if primary(ui, t(lang, "Gương màn hình", "Mirror screen")).clicked() {
                        st.quick_launch_device(&serial, Mode::Mirror, ctx);
                    }
                    if ghost(ui, t(lang, "Màn hình ảo", "Virtual display")).clicked() {
                        st.quick_launch_device(&serial, Mode::NewDisplay, ctx);
                    }
                    if ghost(ui, t(lang, "Camera", "Camera")).clicked() {
                        st.quick_launch_device(&serial, Mode::Camera, ctx);
                    }
                    if ghost(ui, t(lang, "Ghi hình", "Record only")).clicked() {
                        st.quick_launch_device(&serial, Mode::RecordOnly, ctx);
                    }
                    if ghost(ui, t(lang, "Ứng dụng", "Apps")).clicked() {
                        st.tab = Tab::Apps;
                    }
                });
            });
            if !dev.is_ready() {
                ui.add_space(4.0);
                muted(
                    ui,
                    t(
                        lang,
                        "Máy chưa sẵn sàng. Cắm lại cáp và bấm Cho phép gỡ lỗi USB trên điện thoại.",
                        "The phone is not ready. Replug the cable and tap Allow USB debugging on it.",
                    ),
                );
            }

            ui.add_space(12.0);
            card(ui, |ui| {
                ui.set_width(ui.available_width());
                section(ui, t(lang, "Thông tin thiết bị", "Device info"));
                match st.device_info.get(&serial) {
                    Some((info, _)) => {
                        let model = if info.model.trim().is_empty() {
                            dev.title()
                        } else {
                            info.model.clone()
                        };
                        let dash = "—";
                        kv(ui, "Model", &model);
                        kv(
                            ui,
                            "Android",
                            if info.android.trim().is_empty() { dash } else { info.android.as_str() },
                        );
                        kv(ui, "SDK", if info.sdk.trim().is_empty() { dash } else { info.sdk.as_str() });
                        kv(
                            ui,
                            t(lang, "Độ phân giải", "Resolution"),
                            if info.size.trim().is_empty() { dash } else { info.size.as_str() },
                        );
                        kv(
                            ui,
                            t(lang, "Mật độ điểm ảnh", "Density"),
                            if info.density.trim().is_empty() { dash } else { info.density.as_str() },
                        );
                        kv(
                            ui,
                            t(lang, "Pin", "Battery"),
                            if info.battery.trim().is_empty() { dash } else { info.battery.as_str() },
                        );
                    }
                    None => {
                        if dev.is_ready() {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                muted(ui, t(lang, "Đang đọc thông tin…", "Reading device info…"));
                            });
                        } else {
                            muted(
                                ui,
                                t(
                                    lang,
                                    "Cần cấp quyền USB debugging mới đọc được thông tin.",
                                    "USB debugging permission is needed to read device info.",
                                ),
                            );
                        }
                    }
                }
            });

            ui.add_space(12.0);
            let mut edit: Option<String> = None;
            let mut run: Option<String> = None;
            card(ui, |ui| {
                ui.set_width(ui.available_width());
                section(ui, t(lang, "Phiên của thiết bị này", "Sessions on this device"));
                if sessions.is_empty() {
                    muted(
                        ui,
                        t(
                            lang,
                            "Máy này chưa có phiên nào. Tạo phiên để giữ sẵn tuỳ chọn, hoặc mở nhanh bằng các nút ở trên.",
                            "No saved sessions for this phone. Create one to keep your options, or use the buttons above for a quick start.",
                        ),
                    );
                } else {
                    for (i, s) in sessions.iter().enumerate() {
                        if i > 0 {
                            hsep(ui);
                        }
                        ui.horizontal(|ui| {
                            let left = (ui.available_width() - 150.0).max(120.0);
                            ui.allocate_ui_with_layout(vec2(left, 36.0), Layout::top_down(Align::Min), |ui| {
                                ui.spacing_mut().item_spacing.y = 1.0;
                                ui.add(
                                    egui::Label::new(RichText::new(&s.name).strong().size(13.0))
                                        .truncate()
                                        .selectable(false),
                                );
                                let (status, color) = session_status(lang, s, p);
                                ui.add(
                                    egui::Label::new(RichText::new(format!("{} · {}", s.mode, status)).size(11.5).color(color))
                                        .truncate()
                                        .selectable(false),
                                );
                            });
                            ui.allocate_ui_with_layout(
                                vec2(ui.available_width(), 36.0),
                                Layout::right_to_left(Align::Center),
                                |ui| {
                                    if ghost(ui, t(lang, "Chạy", "Run")).clicked() {
                                        run = Some(s.id.clone());
                                    }
                                    if ghost(ui, t(lang, "Sửa", "Edit")).clicked() {
                                        edit = Some(s.id.clone());
                                    }
                                },
                            );
                        });
                    }
                }
            });
            if let Some(id) = edit {
                st.open_edit_instance(&id);
            }
            if let Some(id) = run {
                st.launch_instance(&id, ctx);
            }

            ui.add_space(8.0);
            if ghost(ui, t(lang, "Tạo phiên mới…", "New session…")).clicked() {
                st.device_sel = Some(serial.clone());
                st.open_new_instance(Mode::Mirror);
            }
            ui.add_space(12.0);
        });
}

fn session_status(lang: Lang, s: &SessionRow, p: &Palette) -> (String, Color32) {
    if s.running {
        (t(lang, "đang chạy", "running").to_string(), p.success)
    } else {
        match s.exit {
            Some(Some(code)) => (format!("{} {code}", t(lang, "đã dừng, mã", "stopped, code")), p.muted),
            Some(None) => (t(lang, "đã dừng", "stopped").to_string(), p.muted),
            None => (t(lang, "chưa chạy", "not started").to_string(), p.muted),
        }
    }
}
