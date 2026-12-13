use crate::app::AppState;
use crate::i18n::t;
use crate::model::{InstanceCfg, Lang, Mode};
use crate::options::{self, ArgSpec, HelpSpec, OptKind, OptSpec};
use crate::ui_kit::{self, ghost, primary};
use crate::{shortcut, util};
use egui::{Color32, RichText};

/// Keys that get a dedicated widget elsewhere in the editor (device/app/record/virtual display).
pub const SPECIAL_KEYS: &[&str] = &[
    "record",
    "record-format",
    "record-orientation",
    "time-limit",
    "new-display",
    "start-app",
    "window-title",
    "help",
    "version",
    "list-apps",
    "list-displays",
    "list-cameras",
    "list-encoders",
    "list-camera-sizes",
];

pub fn is_special(key: &str) -> bool {
    SPECIAL_KEYS.contains(&key)
}

/// One row: label (+ help tooltip) on the left, control on the right.
pub fn option_row(ui: &mut egui::Ui, cfg: &mut InstanceCfg, spec: &OptSpec, key: &str, lang: Lang) -> bool {
    let mut changed = false;
    let label = options::label(key, lang);
    ui.horizontal(|ui| {
        let resp = ui.label(RichText::new(label).size(13.0));
        if !spec.desc.is_empty() {
            resp.on_hover_text(spec.desc.clone());
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            changed |= option_control(ui, cfg, spec, key);
        });
    });
    changed
}

pub fn option_control(ui: &mut egui::Ui, cfg: &mut InstanceCfg, spec: &OptSpec, key: &str) -> bool {
    let mut changed = false;
    let present = cfg.opts.contains_key(key);
    let current = cfg.opts.get(key).cloned().unwrap_or_default();
    let kind = options::kind_of(Some(spec), options::meta(key));
    match kind {
        OptKind::Flag => {
            let mut on = present;
            if ui.checkbox(&mut on, "").changed() {
                cfg.set_flag(key, on);
                changed = true;
            }
        }
        OptKind::Enum(values) => {
            let mut cur = if present { current.clone() } else { String::new() };
            let shown = if cur.is_empty() { "Mặc định".to_string() } else { cur.clone() };
            egui::ComboBox::from_id_salt(("opt", key))
                .selected_text(shown)
                .width(170.0)
                .show_ui(ui, |ui| {
                    if ui.selectable_value(&mut cur, String::new(), "Mặc định").changed() {
                        cfg.opts.remove(key);
                        changed = true;
                    }
                    for v in values {
                        if ui.selectable_value(&mut cur, v.to_string(), *v).changed() {
                            cfg.set_opt(key, v);
                            changed = true;
                        }
                    }
                });
        }
        OptKind::Int | OptKind::Float => {
            let mut text = current.clone();
            let hint = match kind {
                OptKind::Int => "số",
                _ => "số thực",
            };
            let resp = ui.add(
                egui::TextEdit::singleline(&mut text)
                    .desired_width(150.0)
                    .hint_text(hint),
            );
            if resp.changed() {
                let ok = text.trim().is_empty()
                    || if kind == OptKind::Int {
                        text.trim().parse::<i64>().is_ok()
                    } else {
                        text.trim().parse::<f64>().is_ok()
                    };
                if text.trim().is_empty() {
                    cfg.opts.remove(key);
                } else {
                    cfg.set_opt(key, text.trim());
                }
                changed = true;
                if !ok {
                    resp.on_hover_text("Giá trị phải là số");
                }
            }
        }
        OptKind::Path => {
            ui.horizontal(|ui| {
                let mut text = current.clone();
                if ui
                    .add(egui::TextEdit::singleline(&mut text).desired_width(240.0).hint_text("đường dẫn"))
                    .changed()
                {
                    if text.trim().is_empty() {
                        cfg.opts.remove(key);
                    } else {
                        cfg.set_opt(key, text.trim());
                    }
                    changed = true;
                }
                if ui.small_button("…").on_hover_text("Chọn tệp").clicked() {
                    if let Some(p) = rfd::FileDialog::new().pick_file() {
                        cfg.set_opt(key, &p.to_string_lossy());
                        changed = true;
                    }
                }
            });
        }
        OptKind::NewDisplay => {
            // raw value with helpful presets: 1920x1080 or 1920x1080/420
            ui.horizontal(|ui| {
                let mut text = current.clone();
                egui::ComboBox::from_id_salt("nd-preset")
                    .selected_text("Mẫu")
                    .width(90.0)
                    .show_ui(ui, |ui| {
                        for preset in [
                            ("", "Mặc định (theo máy)"),
                            ("1280x720", "1280 × 720"),
                            ("1920x1080", "1920 × 1080"),
                            ("2560x1440", "2560 × 1440"),
                            ("1920x1080/420", "1920 × 1080 · 420 dpi"),
                            ("1600x2560/240", "1600 × 2560 · 240 dpi (tablet)"),
                        ] {
                            if ui.selectable_label(text == preset.0, preset.1).clicked() {
                                cfg.set_opt(key, preset.0);
                                changed = true;
                            }
                        }
                    });
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut text)
                        .desired_width(150.0)
                        .hint_text("WxH[/dpi]"),
                );
                if resp.changed() {
                    if text.trim().is_empty() {
                        cfg.set_opt(key, "");
                    } else {
                        cfg.set_opt(key, text.trim());
                    }
                    changed = true;
                }
            });
        }
        OptKind::Tcpip => {
            let mut text = current.clone();
            let resp = ui.add(
                egui::TextEdit::singleline(&mut text)
                    .desired_width(200.0)
                    .hint_text("ip[:port] hoặc +ip"),
            );
            if resp.changed() {
                if text.trim().is_empty() {
                    cfg.opts.remove(key);
                } else {
                    cfg.set_opt(key, text.trim());
                }
                changed = true;
            }
        }
        OptKind::Orientation => {
            let values = ["0", "90", "180", "270", "flip0", "flip90", "flip180", "flip270"];
            let mut cur = if present { current.clone() } else { String::new() };
            let shown = if cur.is_empty() { "Mặc định".to_string() } else { cur.clone() };
            egui::ComboBox::from_id_salt(("opt", key))
                .selected_text(shown)
                .width(120.0)
                .show_ui(ui, |ui| {
                    if ui.selectable_value(&mut cur, String::new(), "Mặc định").changed() {
                        cfg.opts.remove(key);
                        changed = true;
                    }
                    for v in values {
                        if ui.selectable_value(&mut cur, v.to_string(), v).changed() {
                            cfg.set_opt(key, v);
                            changed = true;
                        }
                    }
                });
        }
        OptKind::Text => {
            let mut text = current.clone();
            let resp = ui.add(
                egui::TextEdit::singleline(&mut text)
                    .desired_width(220.0)
                    .hint_text("giá trị"),
            );
            if resp.changed() {
                if text.trim().is_empty() {
                    cfg.opts.remove(key);
                } else {
                    cfg.set_opt(key, text.trim());
                }
                changed = true;
            }
        }
    }
    changed
}

/// Basic (curated) options for a mode, minus the ones with dedicated widgets.
pub fn basic_section(ui: &mut egui::Ui, cfg: &mut InstanceCfg, spec: &HelpSpec, mode: Mode, lang: Lang) -> bool {
    let mut changed = false;
    for key in options::basic_keys(mode) {
        if is_special(key) {
            continue;
        }
        if !spec.supports(key) {
            continue;
        }
        let Some(s) = spec.get(key) else { continue };
        changed |= option_row(ui, cfg, s, key, lang);
    }
    changed
}

/// Every other option exposed by the installed core (full coverage for all scrcpy versions).
pub fn advanced_section(ui: &mut egui::Ui, cfg: &mut InstanceCfg, spec: &HelpSpec, lang: Lang, search: &mut String) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(t(lang, "Tìm tuỳ chọn", "Find option"));
        ui.add(egui::TextEdit::singleline(search).desired_width(240.0).hint_text("--flag, tên…"));
    });
    ui.add_space(4.0);
    let q = search.trim().to_lowercase();
    let mut shown = 0usize;
    egui::ScrollArea::vertical()
        .id_salt("adv-options")
        .max_height(320.0)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for s in &spec.options {
                if is_special(&s.long) {
                    continue;
                }
                let label = options::label(&s.long, lang);
                if !q.is_empty()
                    && !s.long.to_lowercase().contains(&q)
                    && !label.to_lowercase().contains(&q)
                    && !s.desc.to_lowercase().contains(&q)
                {
                    continue;
                }
                shown += 1;
                changed |= option_row(ui, cfg, s, &s.long, lang);
            }
        });
    if shown == 0 {
        ui_kit::small(ui, t(lang, "Không có tuỳ chọn khớp.", "No matching option."));
    }
    changed
}

pub fn mode_picker(ui: &mut egui::Ui, cfg: &mut InstanceCfg, lang: Lang) -> bool {
    let mut changed = false;
    let p = ui_kit::palette(ui_kit::theme_of(ui));
    let gap = 9.0;
    let avail = (ui.available_width() - 4.0).max(220.0);
    let cols = (((avail + gap) / 158.0).floor() as usize).clamp(1, 3);
    for chunk in Mode::ALL.chunks(cols) {
        ui.columns(cols, |columns| {
            for (i, m) in chunk.iter().enumerate() {
                let Some(ui) = columns.get_mut(i) else { break };
                if draw_mode_tile(ui, *m, cfg.mode == *m, lang, &p) {
                    cfg.mode = *m;
                    switch_mode(cfg, *m);
                    changed = true;
                }
            }
        });
        ui.add_space(2.0);
    }
    ui.add_space(2.0);
    changed
}

fn draw_mode_tile(ui: &mut egui::Ui, m: Mode, selected: bool, lang: Lang, p: &ui_kit::Palette) -> bool {
    use egui::{Align, CornerRadius, Layout, Rect, Sense, Stroke, UiBuilder};
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 68.0), Sense::click());
    let bg = if selected { p.accent_soft } else { p.surface };
    let stroke = if selected { Stroke::new(1.4, p.accent) } else { Stroke::new(1.0, p.border) };
    ui.painter().rect_filled(rect, CornerRadius::same(10), bg);
    ui.painter().rect_stroke(rect, CornerRadius::same(10), stroke, egui::StrokeKind::Inside);
    let inner = Rect::from_min_size(rect.left_top() + egui::vec2(10.0, 10.0), rect.size() - egui::vec2(20.0, 20.0));
    ui.scope_builder(
        UiBuilder::new().max_rect(inner).layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui_kit::icon_tile(ui, ui_kit::mode_icon(m), 30.0, p.accent);
            ui.add_space(7.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(RichText::new(m.label(lang)).size(13.0).strong());
                ui.add(
                    egui::Label::new(RichText::new(m.short_hint(lang)).size(10.5).color(p.muted))
                        .truncate()
                        .selectable(false),
                );
            });
        },
    );
    resp.on_hover_text(m.hint(lang)).clicked()
}

pub fn switch_mode(cfg: &mut InstanceCfg, mode: Mode) {
    for k in ["new-display", "video-source", "otg", "no-playback", "no-window", "camera-facing"] {
        cfg.opts.remove(k);
    }
    cfg.mode = mode;
    cfg.apply_mode_defaults();
}

/// Device combo + free serial entry.
pub fn device_picker(ui: &mut egui::Ui, st: &mut AppState, cfg: &mut InstanceCfg) {
    let lang = st.lang();
    let ready: Vec<(String, String)> = st
        .devices
        .iter()
        .filter(|d| d.is_ready())
        .map(|d| (d.serial.clone(), format!("{} · {}", d.title(), d.serial)))
        .collect();
    ui.horizontal(|ui| {
        ui.label(t(lang, "Thiết bị", "Device"));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let shown = if cfg.device.is_empty() {
                t(lang, "Tự chọn khi chạy", "Auto when starting").to_string()
            } else {
                let name = st.device_name(&cfg.device);
                if name == cfg.device {
                    cfg.device.clone()
                } else {
                    format!("{name} · {}", cfg.device)
                }
            };
            egui::ComboBox::from_id_salt("editor-device")
                .selected_text(shown)
                .width(280.0)
                .show_ui(ui, |ui| {
                    if ui.selectable_label(cfg.device.is_empty(), t(lang, "Tự chọn khi chạy", "Auto when starting")).clicked() {
                        cfg.device.clear();
                    }
                    for (serial, label) in &ready {
                        if ui.selectable_label(&cfg.device == serial, label).clicked() {
                            cfg.device = serial.clone();
                        }
                    }
                });
        });
    });
    ui.horizontal(|ui| {
        ui.label(RichText::new(t(lang, "Serial thủ công", "Manual serial")).size(12.0).color(st.pal().muted));
        let resp = ui.add(
            egui::TextEdit::singleline(&mut cfg.device)
                .desired_width(240.0)
                .hint_text("192.168.x.x:5555"),
        );
        if resp.changed() {
            cfg.device = cfg.device.trim().to_string();
        }
    });
}

/// App package picker fed by the scrcpy --list-apps cache.
pub fn app_picker(ui: &mut egui::Ui, st: &mut AppState, cfg: &mut InstanceCfg) {
    let lang = st.lang();
    let serial = cfg.device.clone();
    let apps = st.apps.get(&serial).map(|c| c.apps.clone()).unwrap_or_default();
    let loading = st.apps.get(&serial).map(|c| c.loading).unwrap_or(false);
    ui.horizontal(|ui| {
        ui.label(t(lang, "Ứng dụng", "App"));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let shown = if cfg.app_pkg.is_empty() {
                t(lang, "(không mở app)", "(none)").to_string()
            } else {
                cfg.app_pkg.clone()
            };
            egui::ComboBox::from_id_salt("editor-app")
                .selected_text(util::truncate_middle(&shown, 46))
                .width(300.0)
                .show_ui(ui, |ui| {
                    if ui.selectable_label(cfg.app_pkg.is_empty(), t(lang, "(không mở app)", "(none)")).clicked() {
                        cfg.app_pkg.clear();
                    }
                    for a in &apps {
                        let label = if a.label == a.package {
                            a.package.clone()
                        } else {
                            format!("{}  ·  {}", a.label, a.package)
                        };
                        if ui.selectable_label(cfg.app_pkg == a.package, util::truncate_middle(&label, 70)).clicked() {
                            cfg.app_pkg = a.package.clone();
                        }
                    }
                });
            if ui_kit::ghost(ui, t(lang, "Tải danh sách", "Load list")).clicked() {
                st.load_apps(&serial, true, ui.ctx());
            }
        });
    });
    ui.horizontal(|ui| {
        ui.label(RichText::new("package", ).size(11.5).color(st.pal().muted));
        ui.add(
            egui::TextEdit::singleline(&mut cfg.app_pkg)
                .desired_width(260.0)
                .hint_text("com.example.app"),
        );
        if cfg.mode == Mode::App || cfg.mode == Mode::NewDisplay {
            ui.checkbox(&mut cfg.app_force_stop, t(lang, "Dừng app trước khi mở", "Force-stop first"));
        }
    });
    if loading && apps.is_empty() {
        ui_kit::small(ui, t(lang, "Đang lấy danh sách ứng dụng…", "Loading app list…"));
    }
}

/// Recording card: enable, file, format, time limit.
pub fn record_section(ui: &mut egui::Ui, st: &mut AppState, cfg: &mut InstanceCfg) -> bool {
    let lang = st.lang();
    let p = st.pal();
    let mut changed = false;
    ui.horizontal(|ui| {
        if ui.checkbox(&mut cfg.record, t(lang, "Ghi hình ra tệp", "Record to file")).changed() {
            changed = true;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if cfg.record && ui.small_button(t(lang, "Chọn tệp…", "Choose file…")).clicked() {
                let def = cfg
                    .opt("record-format")
                    .filter(|s| !s.is_empty())
                    .unwrap_or("mp4");
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(format!("{}.{}", util::sanitize_filename(&cfg.display_name()), def))
                    .add_filter("Video", &["mp4", "mkv", "m4a", "mka", "opus", "aac", "flac", "wav"])
                    .save_file()
                {
                    cfg.record_path = path.to_string_lossy().to_string();
                    changed = true;
                }
            }
        });
    });
    if cfg.record {
        ui.horizontal(|ui| {
            ui.label(t(lang, "Tệp", "File"));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let resolved = st.record_path_for(cfg);
                ui_kit::small(ui, util::truncate_middle(&resolved, 60));
            });
        });
        let mut text = cfg.record_path.clone();
        if ui
            .add(
                egui::TextEdit::singleline(&mut text)
                    .desired_width(ui.available_width())
                    .hint_text(t(lang, "Để trống = tự tạo trong Videos/Scrcpy Studio", "Empty = auto in Videos/Scrcpy Studio")),
            )
            .changed()
        {
            cfg.record_path = text;
            changed = true;
        }
        ui.horizontal(|ui| {
            ui.label(t(lang, "Định dạng", "Format"));
            let mut cur = cfg.opt("record-format").unwrap_or("").to_string();
            egui::ComboBox::from_id_salt("rec-format")
                .selected_text(if cur.is_empty() { "mp4".into() } else { cur.clone() })
                .width(100.0)
                .show_ui(ui, |ui| {
                    for f in ["mp4", "mkv", "m4a", "mka", "opus", "aac", "flac", "wav"] {
                        if ui.selectable_value(&mut cur, f.to_string(), f).changed() {
                            cfg.set_opt("record-format", f);
                            changed = true;
                        }
                    }
                });
            ui.add_space(12.0);
            let mut limit = cfg.opt("time-limit").unwrap_or("").to_string();
            ui.label(t(lang, "Giới hạn (giây)", "Limit (seconds)"));
            if ui
                .add(egui::TextEdit::singleline(&mut limit).desired_width(70.0).hint_text("∞"))
                .changed()
            {
                if limit.trim().is_empty() {
                    cfg.opts.remove("time-limit");
                } else {
                    cfg.set_opt("time-limit", limit.trim());
                }
                changed = true;
            }
        });
        ui_kit::small(ui, t(lang, "Ghi hình chỉ hoạt động khi phiên chạy.", "Recording only happens while the instance runs."));
    }
    let _ = p;
    changed
}

/// Build + show the command line preview. Returns the build result.
pub fn command_preview(ui: &mut egui::Ui, st: &mut AppState, cfg: &InstanceCfg) -> options::Built {
    let lang = st.lang();
    let p = st.pal();
    let record_file = if cfg.record {
        let resolved = st.record_path_for(cfg);
        Some(resolved)
    } else {
        None
    };
    let exe = st
        .active_core_exe()
        .unwrap_or_else(|| std::path::PathBuf::from("scrcpy.exe"));
    let built = options::build(cfg, st.help.as_ref(), &exe, record_file.as_deref());
    egui::Frame::default()
        .fill(p.bg)
        .stroke(egui::Stroke::new(1.0, p.border))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(t(lang, "Lệnh sẽ chạy", "Command")).size(12.0).color(p.muted));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button(t(lang, "Sao chép", "Copy")).clicked() {
                        ui.ctx().copy_text(built.command.clone());
                    }
                });
            });
            ui.add(
                egui::Label::new(RichText::new(&built.command).monospace().size(12.0))
                    .wrap()
                    .selectable(true),
            );
        });
    if !built.warnings.is_empty() {
        for w in &built.warnings {
            ui.label(RichText::new(w).size(12.0).color(p.warn));
        }
    }
    built
}

pub fn device_label(st: &AppState, serial: &str) -> String {
    st.device_name(serial)
}

pub fn open_record_folder(path: &str) {
    if let Some(parent) = std::path::Path::new(path).parent() {
        shortcut::open_in_explorer(parent);
    }
}

pub fn small_button_link(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(egui::Button::new(RichText::new(label).size(12.0)).frame(false))
}

pub fn ghost_icon(ui: &mut egui::Ui, label: &str, tip: &str) -> egui::Response {
    ghost(ui, label).on_hover_text(tip)
}

pub fn primary_text(ui: &mut egui::Ui, label: &str, tip: &str) -> egui::Response {
    primary(ui, label).on_hover_text(tip)
}
