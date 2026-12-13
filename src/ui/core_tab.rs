use crate::app::{version_gt, AppState, ToastKind};
use crate::core::CoreSource;
use crate::i18n::{t, ts};
use crate::model::Lang;
use crate::ui_kit::{card, empty_state, ghost, icon_label_button, page_header, pill, primary, Icon};
use crate::{shortcut, util};
use egui::{RichText, Ui};

pub fn show(ui: &mut Ui, st: &mut AppState, ctx: &egui::Context) {
    let mut core_sa = egui::ScrollArea::vertical()
        .id_salt("core-scroll")
        .auto_shrink([false, false]);
    if let Some(off) = st.debug_scroll("core") {
        core_sa = core_sa.vertical_scroll_offset(off);
    }
    core_sa.show(ui, |ui| {
        header(ui, st, ctx);
        ui.add_space(14.0);

        if st.active_core().is_none() && st.dl.is_none() {
            no_core(ui, st, ctx);
            ui.add_space(14.0);
        }
        if st.active_core().is_some() {
            current_core(ui, st, ctx);
            ui.add_space(14.0);
        }
        latest_line(ui, st);
        if st.dl.is_some() {
            download_card(ui, st);
            ui.add_space(14.0);
        }
        cores_card(ui, st, ctx);
        ui.add_space(14.0);
        adb_card(ui, st, ctx);
        ui.add_space(14.0);
        dir_card(ui, st, ctx);
        ui.add_space(14.0);
    });
    st.clear_debug_scroll("core");
}

fn source_label(lang: Lang, src: &CoreSource) -> &'static str {
    match src {
        CoreSource::Installed => t(lang, "Cài trong app", "Installed in app"),
        CoreSource::SystemPath => t(lang, "Trong PATH", "On PATH"),
        CoreSource::Custom => t(lang, "Tuỳ chỉnh", "Custom"),
    }
}

fn core_title(lang: Lang, version: &str) -> String {
    if version.trim().is_empty() {
        ts(lang, "scrcpy (chưa rõ phiên bản)".into(), "scrcpy (unknown version)".into())
    } else {
        format!("scrcpy {version}")
    }
}

fn header(ui: &mut Ui, st: &mut AppState, ctx: &egui::Context) {
    let lang = st.lang();
    let mut check = false;
    let busy = st.update_checking;
    let label = if busy {
        t(lang, "Đang kiểm tra…", "Checking…")
    } else {
        t(lang, "Kiểm tra cập nhật", "Check for updates")
    };
    page_header(
        ui,
        t(lang, "Lõi scrcpy", "scrcpy core"),
        t(
            lang,
            "Lõi không kèm trong app; tải bản chính thức từ GitHub kèm adb và DLL.",
            "The core is not bundled; fetch the official GitHub build with adb and DLLs.",
        ),
        |ui| {
            let r = ui.add_enabled_ui(!busy && st.dl.is_none(), |ui| {
                icon_label_button(ui, Icon::Core, label, false)
            });
            check = r.inner.clicked();
        },
    );
    if check {
        st.check_update(ctx);
    }
}

fn no_core(ui: &mut Ui, st: &mut AppState, ctx: &egui::Context) {
    let lang = st.lang();
    let clicked = empty_state(
        ui,
        t(lang, "Chưa có lõi scrcpy", "No scrcpy core yet"),
        t(
            lang,
            "Tải bản win64 chính thức; app tự giải nén và dùng ngay. Có thể đổi thư mục lõi ở dưới.",
            "Download the official win64 build; the app unpacks and uses it right away. You can change the core folder below.",
        ),
        Some(t(lang, "Tải bản mới nhất", "Download the latest")),
    );
    if clicked {
        if st.update.is_some() {
            st.download_latest(ctx);
        } else {
            st.check_update(ctx);
            st.toast(
                t(lang, "Đang kiểm tra bản mới…", "Checking for a new release…"),
                ToastKind::Info,
            );
        }
    }
}

fn current_core(ui: &mut Ui, st: &mut AppState, ctx: &egui::Context) {
    let lang = st.lang();
    let p = st.pal();
    let Some(core) = st.active_core().cloned() else { return };
    let upd = st.update.clone();
    let newer = upd
        .as_ref()
        .filter(|u| version_gt(&u.version, &core.version))
        .map(|u| u.version.clone());
    let is_latest = upd.is_some() && newer.is_none();
    let busy = st.dl.is_some() || st.update_checking;
    let mut do_update = false;
    let mut do_open = false;
    let mut do_refresh = false;

    card(ui, |ui| {
        ui.label(RichText::new(t(lang, "Đang dùng", "In use")).size(12.5).color(p.muted));
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(core_title(lang, &core.version)).size(19.0).strong());
            ui.add_space(6.0);
            pill(ui, source_label(lang, &core.source), p.accent, true);
            if is_latest {
                pill(ui, t(lang, "Mới nhất", "Up to date"), p.success, true);
            }
            if let Some(v) = &newer {
                let txt = format!("{} {v}", t(lang, "Có bản", "Newer:"));
                pill(ui, &txt, p.warn, true);
            }
        });
        ui.add_space(6.0);
        let path_str = core.exe.to_string_lossy().to_string();
        ui.add(
            egui::Label::new(
                RichText::new(util::truncate_middle(&path_str, 104))
                    .monospace()
                    .size(12.5)
                    .color(p.muted),
            )
            .wrap(),
        )
        .on_hover_text(&path_str);
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if let Some(v) = &newer {
                if !busy {
                    let lbl = format!("{} {v}", t(lang, "Cập nhật lên", "Update to"));
                    do_update = primary(ui, &lbl).clicked();
                }
            }
            do_open = ghost(ui, t(lang, "Mở thư mục lõi", "Open core folder")).clicked();
            do_refresh = ghost(ui, t(lang, "Tải lại danh sách", "Rescan")).clicked();
        });
    });

    if do_update {
        st.download_latest(ctx);
    }
    if do_open {
        shortcut::open_in_explorer(&core.dir());
    }
    if do_refresh {
        st.refresh_cores(ctx);
    }
}

fn latest_line(ui: &mut Ui, st: &AppState) {
    let lang = st.lang();
    let p = st.pal();
    let Some(u) = st.update.as_ref() else { return };
    let text = format!(
        "{} v{} (win64, ~{})",
        t(lang, "Bản mới nhất trên GitHub:", "Latest on GitHub:"),
        u.version,
        util::fmt_bytes(u.size)
    );
    ui.label(RichText::new(text).size(12.0).color(p.muted))
        .on_hover_text(&u.asset_name);
    ui.add_space(6.0);
}

fn download_card(ui: &mut Ui, st: &mut AppState) {
    let lang = st.lang();
    let p = st.pal();
    let Some(d) = st.dl.as_ref() else { return };
    let version = d.version.clone();
    let done = d.done;
    let total = d.total;
    let phase: String = match d.phase.as_str() {
        "download" => t(lang, "đang tải", "downloading").to_string(),
        "extract" => t(lang, "đang giải nén", "extracting").to_string(),
        other => other.to_string(),
    };
    let mut cancel = false;

    card(ui, |ui| {
        let title = format!("scrcpy {version} — {phase}");
        ui.label(RichText::new(title).size(14.0).strong());
        ui.add_space(8.0);
        let frac = if total > 0 {
            (done as f32 / total as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };
        ui.add(
            egui::ProgressBar::new(frac)
                .desired_width(ui.available_width())
                .desired_height(10.0)
                .fill(p.accent),
        );
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let txt = if total > 0 {
                format!("{} / {}", util::fmt_bytes(done), util::fmt_bytes(total))
            } else {
                util::fmt_bytes(done)
            };
            ui.label(RichText::new(txt).monospace().size(12.0).color(p.muted));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                cancel = ghost(ui, t(lang, "Huỷ", "Cancel")).clicked();
            });
        });
    });
    ui.add_space(14.0);

    if cancel {
        st.cancel_download();
    }
}

fn cores_card(ui: &mut Ui, st: &mut AppState, ctx: &egui::Context) {
    let lang = st.lang();
    let p = st.pal();
    let cores = st.cores.clone();
    let active = st.active_core().map(|c| c.exe.clone());
    let mut pick: Option<String> = None;

    card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(t(lang, "Các lõi đã tìm thấy", "Cores found")).strong().size(15.0));
            ui.add_space(6.0);
            ui.label(RichText::new(format!("{}", cores.len())).size(12.0).color(p.muted));
        });
        ui.add_space(6.0);
        if cores.is_empty() {
            ui.label(
                RichText::new(t(
                    lang,
                    "Chưa tìm thấy scrcpy.exe trong thư mục lõi hoặc PATH.",
                    "No scrcpy.exe found in the core folder or PATH.",
                ))
                .size(12.5)
                .color(p.warn),
            );
        } else {
            for c in &cores {
                let selected = active.as_ref() == Some(&c.exe);
                let path = c.exe.to_string_lossy().to_string();
                ui.horizontal(|ui| {
                    crate::ui_kit::status_dot(
                        ui,
                        if selected { p.success } else { p.muted },
                        8.0,
                    );
                    ui.label(RichText::new(core_title(lang, &c.version)).size(14.0).strong());
                    ui.add_space(4.0);
                    pill(
                        ui,
                        source_label(lang, &c.source),
                        if selected { p.success } else { p.muted },
                        selected,
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if selected {
                            crate::ui_kit::small(ui, t(lang, "đang dùng", "in use"));
                        } else if ui.small_button(t(lang, "Dùng", "Use")).clicked() {
                            pick = Some(path.clone());
                        }
                    });
                });
                ui.add(
                    egui::Label::new(
                        RichText::new(util::truncate_middle(&path, 104))
                            .monospace()
                            .size(11.5)
                            .color(p.muted),
                    )
                    .wrap(),
                )
                .on_hover_text(&path);
                ui.add_space(8.0);
            }
        }
    });

    if let Some(exe) = pick {
        st.select_core(exe, ctx);
    }
}

fn adb_card(ui: &mut Ui, st: &mut AppState, ctx: &egui::Context) {
    let lang = st.lang();
    let p = st.pal();
    let adb = st.adb.clone();
    let custom = st.data.settings.adb_path.trim().to_string();
    let core_dir = st.active_core().map(|c| c.dir());
    let mut restart = false;
    let mut kill = false;
    let mut refind = false;

    card(ui, |ui| {
        ui.label(RichText::new(t(lang, "ADB", "ADB")).strong().size(15.0));
        ui.add_space(6.0);
        match &adb {
            Some(path) => {
                let is_custom = !custom.is_empty()
                    && path.to_string_lossy().eq_ignore_ascii_case(&custom);
                let in_core = core_dir.as_ref().map(|d| path.starts_with(d)).unwrap_or(false);
                let src = if is_custom {
                    t(lang, "Đường dẫn tuỳ chỉnh", "Custom path")
                } else if in_core {
                    t(lang, "Trong lõi scrcpy", "Inside the scrcpy core")
                } else {
                    t(lang, "Trong PATH", "On PATH")
                };
                ui.horizontal(|ui| {
                    pill(ui, src, p.accent, true);
                });
                ui.add_space(4.0);
                let adb_str = path.to_string_lossy().to_string();
                ui.add(
                    egui::Label::new(
                        RichText::new(util::truncate_middle(&adb_str, 104))
                            .monospace()
                            .size(12.5)
                            .color(p.muted),
                    )
                    .wrap(),
                )
                .on_hover_text(&adb_str);
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    restart = ghost(ui, t(lang, "Khởi động lại adb server", "Restart adb server")).clicked();
                    kill = ghost(ui, t(lang, "Kill server", "Kill server")).clicked();
                });
            }
            None => {
                ui.label(
                    RichText::new(t(
                        lang,
                        "Chưa tìm thấy adb.exe. Cài lõi scrcpy hoặc chọn adb trong Cài đặt.",
                        "adb.exe not found. Install a scrcpy core or pick adb in Settings.",
                    ))
                    .size(12.5)
                    .color(p.warn),
                );
                ui.add_space(6.0);
                refind = ghost(ui, t(lang, "Tìm lại", "Search again")).clicked();
            }
        }
    });

    if restart {
        st.adb_action(
            "adb".to_string(),
            |adb| {
                let _ = crate::adb::kill_server(adb);
                crate::adb::start_server(adb)
            },
            ctx,
        );
    }
    if kill {
        st.adb_action("adb".to_string(), |adb| crate::adb::kill_server(adb), ctx);
    }
    if refind {
        st.ensure_adb();
    }
}

fn dir_card(ui: &mut Ui, st: &mut AppState, ctx: &egui::Context) {
    let lang = st.lang();
    let p = st.pal();
    let cur = st.data.settings.core_dir.clone();
    let mut choose = false;
    let mut open = false;

    card(ui, |ui| {
        ui.label(RichText::new(t(lang, "Thư mục lõi", "Core folder")).strong().size(15.0));
        ui.add_space(6.0);
        ui.add(
            egui::Label::new(
                RichText::new(util::truncate_middle(&cur, 104))
                    .monospace()
                    .size(12.5)
                    .color(p.muted),
            )
            .wrap(),
        )
        .on_hover_text(&cur);
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            choose = ghost(ui, t(lang, "Chọn…", "Choose…")).clicked();
            open = ghost(ui, t(lang, "Mở thư mục", "Open folder")).clicked();
        });
    });

    if open {
        shortcut::open_in_explorer(std::path::Path::new(&cur));
    }
    if choose {
        if let Some(dir) = rfd::FileDialog::new().set_directory(cur.as_str()).pick_folder() {
            st.data.settings.core_dir = dir.to_string_lossy().to_string();
            st.touch();
            st.refresh_cores(ctx);
        }
    }
}

