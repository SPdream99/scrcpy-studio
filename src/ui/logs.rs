use crate::app::AppState;
use crate::i18n::t;
use crate::ui_kit;
use crate::util;
use egui::RichText;

pub fn show(st: &mut AppState, ctx: &egui::Context) {
    let Some(id) = st.ui.logs_view.clone() else { return };
    let lang = st.lang();
    let p = st.pal();
    let name = st
        .data
        .instances
        .iter()
        .find(|c| c.id == id)
        .map(|c| c.display_name())
        .unwrap_or_else(|| id.clone());
    let buf = st.logs.get(&id).cloned();
    let log_path = st.running.get(&id).map(|r| r.log_path.clone());
    let mut open = true;
    egui::Window::new(format!("{} · {name}", t(lang, "Nhật ký", "Log")))
        .id(egui::Id::new("logs-window"))
        .collapsible(false)
        .resizable(true)
        .default_size([760.0, 480.0])
        .open(&mut open)
        .show(ctx, |ui| {
            let lines: Vec<String> = buf
                .as_ref()
                .map(|b| {
                    b.lock()
                        .map(|g| {
                            let start = g.len().saturating_sub(800);
                            g[start..].to_vec()
                        })
                        .unwrap_or_default()
                })
                .unwrap_or_default();
            ui.horizontal(|ui| {
                ui_kit::small(
                    ui,
                    format!("{} {}", lines.len(), t(lang, "dòng gần nhất", "recent lines")),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button(t(lang, "Sao chép", "Copy")).clicked() {
                        ui.ctx().copy_text(lines.join("\n"));
                    }
                    if ui.small_button(t(lang, "Mở tệp log", "Open log file")).clicked() {
                        if let Some(path) = &log_path {
                            let _ = std::process::Command::new("explorer.exe")
                                .arg(format!("/select,{}", path.display()))
                                .spawn();
                        }
                    }
                });
            });
            ui_kit::hsep(ui);
            egui::ScrollArea::vertical()
                .id_salt("log-scroll")
                .auto_shrink([false, false])
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    if lines.is_empty() {
                        ui_kit::small(ui, t(lang, "Chưa có dòng log nào.", "No log lines yet."));
                    }
                    for line in &lines {
                        let color = if line.to_lowercase().contains("error") || line.contains("Exception") {
                            p.danger
                        } else if line.to_lowercase().contains("warn") {
                            p.warn
                        } else {
                            p.text
                        };
                        ui.add(
                            egui::Label::new(RichText::new(line).monospace().size(11.5).color(color))
                                .wrap()
                                .selectable(true),
                        );
                    }
                });
        });
    if !open {
        st.ui.logs_view = None;
    }
}

fn short_path(path: &std::path::Path) -> String {
    util::truncate_middle(&path.to_string_lossy(), 70)
}
