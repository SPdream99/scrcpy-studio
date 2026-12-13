use crate::model::{Mode, Theme};
use egui::{Color32, CornerRadius, Pos2, Rect, Response, RichText, Sense, Stroke, Ui, Vec2};

pub struct Palette {
    pub bg: Color32,
    pub panel: Color32,
    pub surface: Color32,
    pub surface_hi: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub success: Color32,
    pub warn: Color32,
    pub danger: Color32,
}

pub fn palette(theme: Theme) -> Palette {
    match theme {
        Theme::Dark => Palette {
            bg: Color32::from_rgb(13, 16, 22),
            panel: Color32::from_rgb(17, 21, 28),
            surface: Color32::from_rgb(22, 27, 36),
            surface_hi: Color32::from_rgb(30, 37, 49),
            border: Color32::from_rgb(38, 48, 64),
            text: Color32::from_rgb(232, 236, 244),
            muted: Color32::from_rgb(150, 162, 182),
            accent: Color32::from_rgb(86, 148, 255),
            accent_soft: Color32::from_rgba_unmultiplied(86, 148, 255, 42),
            success: Color32::from_rgb(52, 211, 153),
            warn: Color32::from_rgb(250, 191, 66),
            danger: Color32::from_rgb(248, 113, 113),
        },
        Theme::Light => Palette {
            bg: Color32::from_rgb(245, 247, 251),
            panel: Color32::from_rgb(252, 253, 255),
            surface: Color32::from_rgb(255, 255, 255),
            surface_hi: Color32::from_rgb(238, 242, 248),
            border: Color32::from_rgb(212, 220, 232),
            text: Color32::from_rgb(24, 31, 42),
            muted: Color32::from_rgb(96, 110, 128),
            accent: Color32::from_rgb(37, 99, 235),
            accent_soft: Color32::from_rgba_unmultiplied(37, 99, 235, 32),
            success: Color32::from_rgb(5, 150, 105),
            warn: Color32::from_rgb(180, 120, 0),
            danger: Color32::from_rgb(220, 38, 38),
        },
    }
}

pub trait ThemeExt {
    fn into_theme(self) -> Theme;
}
impl ThemeExt for bool {
    fn into_theme(self) -> Theme {
        if self {
            Theme::Dark
        } else {
            Theme::Light
        }
    }
}

pub fn theme_of(ui: &Ui) -> Theme {
    ThemeExt::into_theme(ui.visuals().dark_mode)
}

pub fn apply_style(ctx: &egui::Context, theme: Theme) {
    let p = palette(theme);
    let mut visuals = match theme {
        Theme::Dark => egui::Visuals::dark(),
        Theme::Light => egui::Visuals::light(),
    };
    visuals.panel_fill = p.bg;
    visuals.window_fill = p.panel;
    visuals.extreme_bg_color = p.bg;
    visuals.faint_bg_color = p.surface;
    visuals.override_text_color = Some(p.text);
    visuals.selection.bg_fill = p.accent;
    visuals.selection.stroke = Stroke::new(1.0, p.text);
    visuals.hyperlink_color = p.accent;
    visuals.window_stroke = Stroke::new(1.0, p.border);
    visuals.window_corner_radius = CornerRadius::same(12);
    visuals.widgets.noninteractive.bg_fill = p.panel;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.muted);
    visuals.widgets.inactive.bg_fill = p.surface;
    visuals.widgets.inactive.weak_bg_fill = p.surface;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, p.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text);
    visuals.widgets.hovered.bg_fill = p.surface_hi;
    visuals.widgets.hovered.weak_bg_fill = p.surface_hi;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, p.accent.gamma_multiply(0.7));
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, p.text);
    visuals.widgets.active.bg_fill = p.accent;
    visuals.widgets.active.weak_bg_fill = p.accent;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, p.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.open.bg_fill = p.surface_hi;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, p.accent);
    ctx.set_visuals(visuals);

    ctx.style_mut(|style| {
        use egui::{FontFamily, FontId, TextStyle};
        style.text_styles.insert(TextStyle::Heading, FontId::new(22.0, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Body, FontId::new(14.0, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Button, FontId::new(13.5, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Small, FontId::new(12.0, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Monospace, FontId::new(12.5, FontFamily::Monospace));
        style.spacing.item_spacing = egui::vec2(9.0, 7.0);
        style.spacing.button_padding = egui::vec2(11.0, 5.0);
        style.spacing.interact_size.y = 28.0;
        style.visuals.widgets.inactive.corner_radius = CornerRadius::same(7);
        style.visuals.widgets.hovered.corner_radius = CornerRadius::same(7);
        style.visuals.widgets.active.corner_radius = CornerRadius::same(7);
        style.visuals.widgets.noninteractive.corner_radius = CornerRadius::same(7);
    });
}

pub fn fonts_available() -> bool {
    std::path::Path::new(r"C:\Windows\Fonts\segoeui.ttf").exists()
}

pub fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let mut any = false;
    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
        fonts.font_data.insert("segoe".to_owned(), egui::FontData::from_owned(bytes).into());
        if let Some(f) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            f.insert(0, "segoe".to_owned());
        }
        any = true;
    }
    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\seguisb.ttf") {
        fonts.font_data.insert("segoe-semibold".to_owned(), egui::FontData::from_owned(bytes).into());
        if let Some(f) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            f.insert(0, "segoe-semibold".to_owned());
        }
        any = true;
    }
    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\consola.ttf") {
        fonts.font_data.insert("consolas".to_owned(), egui::FontData::from_owned(bytes).into());
        if let Some(f) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            f.insert(0, "consolas".to_owned());
        }
        any = true;
    }
    if any {
        ctx.set_fonts(fonts);
    }
}

// ---------------------------------------------------------------------------------------------
// Icons (drawn with the painter: no emoji, no image assets, crisp at any size)
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Devices,
    Mirror,
    Display,
    Camera,
    App,
    Record,
    Otg,
    Core,
    Settings,
    Play,
    Stop,
    Restart,
    Log,
    Copy,
    Shortcut,
    Trash,
    Plus,
    Refresh,
    Wireless,
    Link,
    Search,
    Chevron,
}

pub fn mode_icon(mode: Mode) -> Icon {
    match mode {
        Mode::Mirror => Icon::Mirror,
        Mode::NewDisplay => Icon::Display,
        Mode::Camera => Icon::Camera,
        Mode::App => Icon::App,
        Mode::RecordOnly => Icon::Record,
        Mode::Otg => Icon::Otg,
    }
}

fn arc_points(c: Pos2, r: f32, start_deg: f32, end_deg: f32, n: usize) -> Vec<Pos2> {
    let mut pts = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let a = (start_deg + (end_deg - start_deg) * t).to_radians();
        pts.push(Pos2::new(c.x + r * a.cos(), c.y + r * a.sin()));
    }
    pts
}

fn outline(painter: &egui::Painter, rect: Rect, cr: CornerRadius, stroke: Stroke) {
    painter.rect_stroke(rect, cr, stroke, egui::StrokeKind::Inside);
}

pub fn paint_icon(painter: &egui::Painter, rect: Rect, icon: Icon, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.5;
    let s = Stroke::new((r * 0.17).max(1.2), color);
    let line = |pts: Vec<Pos2>| painter.add(egui::Shape::line(pts, s));
    let rr = |w: f32, h: f32| Rect::from_center_size(c, Vec2::new(r * w, r * h));
    match icon {
        Icon::Devices => {
            // A monitor and a phone side by side: "my devices".
            outline(
                painter,
                Rect::from_center_size(Pos2::new(c.x - r * 0.18, c.y - r * 0.12), Vec2::new(r * 1.05, r * 0.75)),
                CornerRadius::same(3),
                s,
            );
            line(vec![Pos2::new(c.x - r * 0.18, c.y + r * 0.26), Pos2::new(c.x - r * 0.18, c.y + r * 0.46)]);
            line(vec![Pos2::new(c.x - r * 0.44, c.y + r * 0.46), Pos2::new(c.x + r * 0.08, c.y + r * 0.46)]);
            outline(
                painter,
                Rect::from_center_size(Pos2::new(c.x + r * 0.52, c.y + r * 0.08), Vec2::new(r * 0.5, r * 1.05)),
                CornerRadius::same(2),
                s,
            );
        }
        Icon::Mirror => {
            // Screen + cast waves: the "mirror the phone on the PC" action.
            outline(
                painter,
                Rect::from_center_size(Pos2::new(c.x + r * 0.12, c.y - r * 0.1), Vec2::new(r * 1.3, r * 0.9)),
                CornerRadius::same(3),
                s,
            );
            line(vec![Pos2::new(c.x + r * 0.12, c.y + r * 0.35), Pos2::new(c.x + r * 0.12, c.y + r * 0.6)]);
            line(vec![Pos2::new(c.x - r * 0.16, c.y + r * 0.6), Pos2::new(c.x + r * 0.4, c.y + r * 0.6)]);
            painter.circle_filled(Pos2::new(c.x - r * 0.52, c.y + r * 0.56), r * 0.1, color);
            painter.add(egui::Shape::line(
                arc_points(Pos2::new(c.x - r * 0.52, c.y + r * 0.56), r * 0.3, -90.0, 0.0, 8),
                Stroke::new(s.width, color),
            ));
            painter.add(egui::Shape::line(
                arc_points(Pos2::new(c.x - r * 0.52, c.y + r * 0.56), r * 0.52, -90.0, 0.0, 8),
                Stroke::new(s.width, color),
            ));
        }
        Icon::Display => {
            outline(painter, Rect::from_center_size(Pos2::new(c.x, c.y - r * 0.16), Vec2::new(r * 1.5, r * 1.0)), CornerRadius::same(3), s);
            line(vec![Pos2::new(c.x, c.y + r * 0.34), Pos2::new(c.x, c.y + r * 0.62)]);
            line(vec![Pos2::new(c.x - r * 0.36, c.y + r * 0.62), Pos2::new(c.x + r * 0.36, c.y + r * 0.62)]);
        }
        Icon::Camera => {
            outline(painter, Rect::from_center_size(Pos2::new(c.x, c.y + r * 0.06), Vec2::new(r * 1.5, r * 1.02)), CornerRadius::same(4), s);
            painter.circle_stroke(Pos2::new(c.x, c.y + r * 0.06), r * 0.3, s);
            painter.rect_filled(Rect::from_center_size(Pos2::new(c.x - r * 0.42, c.y - r * 0.58), Vec2::new(r * 0.34, r * 0.2)), 2.0, color);
        }
        Icon::App => {
            let q = r * 0.34;
            for (dx, dy) in [(-0.42f32, -0.42f32), (0.42, -0.42), (-0.42, 0.42), (0.42, 0.42)] {
                painter.rect_filled(Rect::from_center_size(Pos2::new(c.x + r * dx, c.y + r * dy), Vec2::splat(q * 1.7)), 2.0, color);
            }
        }
        Icon::Record => {
            painter.circle_stroke(c, r * 0.72, s);
            painter.circle_filled(c, r * 0.34, color);
        }
        Icon::Otg => {
            outline(painter, Rect::from_center_size(Pos2::new(c.x - r * 0.36, c.y), Vec2::new(r * 0.7, r * 1.16)), CornerRadius::same(3), s);
            line(vec![Pos2::new(c.x + r * 0.02, c.y), Pos2::new(c.x + r * 0.5, c.y)]);
            outline(painter, Rect::from_center_size(Pos2::new(c.x + r * 0.66, c.y), Vec2::new(r * 0.32, r * 0.5)), CornerRadius::same(2), s);
        }
        Icon::Core => {
            outline(painter, rr(1.0, 1.0), CornerRadius::same(3), s);
            outline(painter, rr(0.42, 0.42), CornerRadius::same(1), s);
            for i in [-0.32f32, 0.0, 0.32] {
                line(vec![Pos2::new(c.x + r * i, c.y - r * 0.5), Pos2::new(c.x + r * i, c.y - r * 0.78)]);
                line(vec![Pos2::new(c.x + r * i, c.y + r * 0.5), Pos2::new(c.x + r * i, c.y + r * 0.78)]);
                line(vec![Pos2::new(c.x - r * 0.5, c.y + r * i), Pos2::new(c.x - r * 0.78, c.y + r * i)]);
                line(vec![Pos2::new(c.x + r * 0.5, c.y + r * i), Pos2::new(c.x + r * 0.78, c.y + r * i)]);
            }
        }
        Icon::Settings => {
            painter.circle_stroke(c, r * 0.34, s);
            for k in 0..8 {
                let a = (k as f32 * 45.0).to_radians();
                line(vec![
                    Pos2::new(c.x + r * 0.52 * a.cos(), c.y + r * 0.52 * a.sin()),
                    Pos2::new(c.x + r * 0.78 * a.cos(), c.y + r * 0.78 * a.sin()),
                ]);
            }
        }
        Icon::Play => {
            painter.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(c.x - r * 0.36, c.y - r * 0.52),
                    Pos2::new(c.x - r * 0.36, c.y + r * 0.52),
                    Pos2::new(c.x + r * 0.55, c.y),
                ],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Stop => {
            painter.rect_filled(Rect::from_center_size(c, Vec2::splat(r * 0.86)), 2.5, color);
        }
        Icon::Restart => {
            painter.add(egui::Shape::line(arc_points(c, r * 0.62, -60.0, 240.0, 24), s));
            let tip = Pos2::new(c.x + r * 0.62 * (-60f32).to_radians().cos(), c.y + r * 0.62 * (-60f32).to_radians().sin());
            painter.add(egui::Shape::convex_polygon(
                vec![
                    tip,
                    Pos2::new(tip.x - r * 0.18, tip.y - r * 0.26),
                    Pos2::new(tip.x + r * 0.22, tip.y - r * 0.12),
                ],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Log => {
            for (i, w) in [0.9f32, 0.62, 0.78].iter().enumerate() {
                let y = c.y + (i as f32 - 1.0) * r * 0.42;
                line(vec![Pos2::new(c.x - r * 0.5, y), Pos2::new(c.x - r * 0.5 + r * w, y)]);
            }
        }
        Icon::Copy => {
            outline(painter, Rect::from_center_size(Pos2::new(c.x - r * 0.1, c.y - r * 0.12), Vec2::splat(r * 0.9)), CornerRadius::same(2), s);
            outline(painter, Rect::from_center_size(Pos2::new(c.x + r * 0.18, c.y + r * 0.18), Vec2::splat(r * 0.9)), CornerRadius::same(2), s);
        }
        Icon::Shortcut => {
            outline(painter, Rect::from_center_size(Pos2::new(c.x - r * 0.16, c.y + r * 0.16), Vec2::splat(r * 0.86)), CornerRadius::same(2), s);
            line(vec![Pos2::new(c.x + r * 0.1, c.y - r * 0.1), Pos2::new(c.x + r * 0.62, c.y - r * 0.62)]);
            line(vec![Pos2::new(c.x + r * 0.36, c.y - r * 0.62), Pos2::new(c.x + r * 0.62, c.y - r * 0.62)]);
            line(vec![Pos2::new(c.x + r * 0.62, c.y - r * 0.62), Pos2::new(c.x + r * 0.62, c.y - r * 0.36)]);
        }
        Icon::Trash => {
            line(vec![Pos2::new(c.x - r * 0.56, c.y - r * 0.4), Pos2::new(c.x + r * 0.56, c.y - r * 0.4)]);
            line(vec![Pos2::new(c.x - r * 0.16, c.y - r * 0.62), Pos2::new(c.x + r * 0.16, c.y - r * 0.62)]);
            line(vec![Pos2::new(c.x - r * 0.4, c.y - r * 0.4), Pos2::new(c.x - r * 0.3, c.y + r * 0.62)]);
            line(vec![Pos2::new(c.x + r * 0.4, c.y - r * 0.4), Pos2::new(c.x + r * 0.3, c.y + r * 0.62)]);
            line(vec![Pos2::new(c.x - r * 0.3, c.y + r * 0.62), Pos2::new(c.x + r * 0.3, c.y + r * 0.62)]);
        }
        Icon::Plus => {
            line(vec![Pos2::new(c.x - r * 0.55, c.y), Pos2::new(c.x + r * 0.55, c.y)]);
            line(vec![Pos2::new(c.x, c.y - r * 0.55), Pos2::new(c.x, c.y + r * 0.55)]);
        }
        Icon::Refresh => {
            painter.add(egui::Shape::line(arc_points(c, r * 0.58, 30.0, 300.0, 22), s));
            let tip = Pos2::new(c.x + r * 0.58 * 30f32.to_radians().cos(), c.y + r * 0.58 * 30f32.to_radians().sin());
            painter.add(egui::Shape::convex_polygon(
                vec![tip, Pos2::new(tip.x + r * 0.18, tip.y - r * 0.28), Pos2::new(tip.x + r * 0.3, tip.y + r * 0.06)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Wireless => {
            painter.circle_filled(Pos2::new(c.x, c.y + r * 0.42), r * 0.12, color);
            for (i, rad) in [0.42f32, 0.68, 0.94].iter().enumerate() {
                let _ = i;
                painter.add(egui::Shape::line(arc_points(Pos2::new(c.x, c.y + r * 0.42), r * rad, -135.0, -45.0, 10), s));
            }
        }
        Icon::Link => {
            outline(painter, Rect::from_center_size(Pos2::new(c.x - r * 0.26, c.y), Vec2::new(r * 0.8, r * 0.46)), CornerRadius::same(6), s);
            outline(painter, Rect::from_center_size(Pos2::new(c.x + r * 0.26, c.y), Vec2::new(r * 0.8, r * 0.46)), CornerRadius::same(6), s);
        }
        Icon::Search => {
            painter.circle_stroke(Pos2::new(c.x - r * 0.12, c.y - r * 0.12), r * 0.44, s);
            line(vec![Pos2::new(c.x + r * 0.2, c.y + r * 0.2), Pos2::new(c.x + r * 0.55, c.y + r * 0.55)]);
        }
        Icon::Chevron => {
            line(vec![Pos2::new(c.x - r * 0.35, c.y - r * 0.2), Pos2::new(c.x, c.y + r * 0.22)]);
            line(vec![Pos2::new(c.x + r * 0.35, c.y - r * 0.2), Pos2::new(c.x, c.y + r * 0.22)]);
        }
    }
}

pub fn icon(ui: &mut Ui, icon: Icon, size: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_icon(ui.painter(), rect, icon, color);
}

pub fn icon_button(ui: &mut Ui, icon: Icon, tip: &str) -> Response {
    let p = palette(theme_of(ui));
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(7), p.surface_hi);
    }
    paint_icon(ui.painter(), rect.shrink(6.0), icon, if resp.hovered() { p.text } else { p.muted });
    resp.on_hover_text(tip)
}

pub fn icon_label_button(ui: &mut Ui, ic: Icon, label: &str, primary_style: bool) -> Response {
    let p = palette(theme_of(ui));
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(ui.fonts(|f| f.layout_no_wrap(label.to_string(), egui::FontId::proportional(13.5), p.text).size().x) + 44.0, 30.0),
        Sense::click(),
    );
    let bg = if primary_style {
        if resp.hovered() { p.accent.gamma_multiply(0.9) } else { p.accent }
    } else if resp.hovered() {
        p.surface_hi
    } else {
        p.surface
    };
    ui.painter().rect_filled(rect, CornerRadius::same(7), bg);
    if !primary_style {
        outline(ui.painter(), rect, CornerRadius::same(7), Stroke::new(1.0, p.border));
    }
    let fg = if primary_style { Color32::WHITE } else { p.text };
    let icon_rect = Rect::from_min_size(Pos2::new(rect.left() + 8.0, rect.center().y - 8.0), Vec2::splat(16.0));
    paint_icon(ui.painter(), icon_rect, ic, fg);
    ui.painter().text(
        Pos2::new(rect.left() + 30.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(13.5),
        fg,
    );
    resp
}

/// Standard page heading with one-line subtitle and right-aligned actions.
pub fn page_header(ui: &mut Ui, title: &str, subtitle: &str, actions: impl FnOnce(&mut Ui)) {
    let p = palette(theme_of(ui));
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(title).size(22.0).strong());
            if !subtitle.is_empty() {
                ui.add_space(1.0);
                ui.label(RichText::new(subtitle).size(12.5).color(p.muted));
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            actions(ui);
        });
    });
    ui.add_space(12.0);
}

/// Sidebar navigation row. `count` renders on the right as muted metadata.
pub fn nav_item(ui: &mut Ui, ic: Icon, label: &str, selected: bool, count: Option<String>) -> Response {
    let p = palette(theme_of(ui));
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 34.0), Sense::click());
    if selected {
        ui.painter().rect_filled(rect, CornerRadius::same(8), p.accent_soft);
        let bar = Rect::from_min_size(Pos2::new(rect.left() + 1.0, rect.top() + 7.0), Vec2::new(3.0, 20.0));
        ui.painter().rect_filled(bar, CornerRadius::same(2), p.accent);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(8), p.surface);
    }
    let fg = if selected { p.text } else { p.muted };
    let icon_rect = Rect::from_min_size(Pos2::new(rect.left() + 12.0, rect.center().y - 8.0), Vec2::splat(16.0));
    paint_icon(ui.painter(), icon_rect, ic, if selected { p.accent } else { fg });
    ui.painter().text(
        Pos2::new(rect.left() + 38.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(13.5),
        fg,
    );
    if let Some(c) = count {
        ui.painter().text(
            Pos2::new(rect.right() - 10.0, rect.center().y),
            egui::Align2::RIGHT_CENTER,
            c,
            egui::FontId::proportional(11.5),
            p.muted,
        );
    }
    resp
}

pub fn section_label(ui: &mut Ui, text: &str) {
    let p = palette(theme_of(ui));
    ui.add_space(2.0);
    ui.label(RichText::new(text.to_uppercase()).size(10.5).strong().color(p.muted));
    ui.add_space(2.0);
}

pub fn avatar(ui: &mut Ui, text: &str, size: f32, seed: usize) -> Rect {
    let p = palette(theme_of(ui));
    let hue = (seed as f32 * 47.0) % 360.0;
    let color: Color32 = egui::ecolor::Hsva::new(hue / 360.0, 0.45, 0.75, 1.0).into();
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same((size * 0.24) as u8), color.gamma_multiply(0.22));
    let letter = text.chars().next().unwrap_or('?').to_uppercase().next().unwrap_or('?');
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        letter.to_string(),
        egui::FontId::proportional(size * 0.46),
        color,
    );
    let _ = p;
    rect
}

/// Drawn empty-state illustration: a phone with a cable and signal dots.
pub fn illustration(ui: &mut Ui, size: Vec2) {
    let p = palette(theme_of(ui));
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    let c = rect.center();
    let stroke = Stroke::new(1.6, p.border);
    // phone
    let phone = Rect::from_center_size(Pos2::new(c.x - size.x * 0.12, c.y - size.y * 0.02), Vec2::new(size.x * 0.26, size.y * 0.5));
    painter.rect_filled(phone, CornerRadius::same(10), p.surface);
    outline(painter, phone, CornerRadius::same(10), Stroke::new(1.8, p.muted));
    painter.line_segment(
        [Pos2::new(phone.center().x - phone.width() * 0.16, phone.top() + 8.0), Pos2::new(phone.center().x + phone.width() * 0.16, phone.top() + 8.0)],
        Stroke::new(2.0, p.muted),
    );
    // screen glow
    let screen = phone.shrink2(Vec2::new(7.0, 16.0));
    painter.rect_filled(screen, CornerRadius::same(5), p.accent.gamma_multiply(0.16));
    // cable
    let start = Pos2::new(phone.right(), phone.center().y + 4.0);
    let end = Pos2::new(rect.right() - size.x * 0.16, phone.center().y + 4.0);
    painter.add(egui::Shape::line(
        vec![
            start,
            Pos2::new(start.x + size.x * 0.08, start.y),
            Pos2::new(end.x - size.x * 0.08, end.y + size.y * 0.06),
            end,
        ],
        stroke,
    ));
    outline(painter, 
        Rect::from_center_size(Pos2::new(end.x + 6.0, end.y + size.y * 0.06), Vec2::new(12.0, 8.0)),
        CornerRadius::same(2),
        Stroke::new(1.5, p.muted),
    );
    // signal arcs
    for i in 0..3 {
        let rad = 14.0 + i as f32 * 11.0;
        painter.add(egui::Shape::line(
            arc_points(Pos2::new(phone.left() - 4.0, phone.top() - 2.0), rad, -80.0, -10.0, 10),
            Stroke::new(1.5, p.accent.gamma_multiply(0.35 + 0.15 * i as f32)),
        ));
    }
}

/// Small rounded icon tile used in cards.
pub fn icon_tile(ui: &mut Ui, ic: Icon, size: f32, tint: Color32) -> Rect {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same((size * 0.3) as u8), tint.gamma_multiply(0.16));
    paint_icon(ui.painter(), rect.shrink(size * 0.24), ic, tint);
    rect
}

pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let p = palette(theme_of(ui));
    egui::Frame::default()
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::same(15))
        .show(ui, |ui| add(ui))
        .inner
}

pub fn card_soft<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let p = palette(theme_of(ui));
    egui::Frame::default()
        .fill(p.surface.gamma_multiply(0.55))
        .stroke(Stroke::new(1.0, p.border.gamma_multiply(0.7)))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| add(ui))
        .inner
}

pub fn hsep(ui: &mut Ui) {
    let p = palette(theme_of(ui));
    let rect = ui.available_rect_before_wrap();
    let y = rect.top() + 2.0;
    ui.painter().hline(rect.x_range(), y, Stroke::new(1.0, p.border.gamma_multiply(0.7)));
    ui.add_space(6.0);
}

pub fn status_dot(ui: &mut Ui, color: Color32, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    ui.painter().circle_filled(rect.center(), size * 0.38, color);
}

pub fn pill(ui: &mut Ui, text: &str, color: Color32, filled: bool) {
    let p = palette(theme_of(ui));
    let bg = if filled { color.gamma_multiply(0.16) } else { Color32::TRANSPARENT };
    let stroke = if filled { Stroke::NONE } else { Stroke::new(1.0, p.border) };
    egui::Frame::default()
        .fill(bg)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(20))
        .inner_margin(egui::Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.5).color(color));
        });
}

pub fn muted(ui: &mut Ui, text: impl Into<String>) {
    let p = palette(theme_of(ui));
    ui.label(RichText::new(text.into()).color(p.muted));
}

pub fn small(ui: &mut Ui, text: impl Into<String>) {
    let p = palette(theme_of(ui));
    ui.label(RichText::new(text.into()).size(12.0).color(p.muted));
}

pub fn mono(ui: &mut Ui, text: impl Into<String>) -> Response {
    ui.label(RichText::new(text.into()).monospace().size(12.0))
}

pub fn section(ui: &mut Ui, title: &str) {
    ui.add_space(8.0);
    ui.label(RichText::new(title).strong().size(15.0));
    ui.add_space(2.0);
    hsep(ui);
}

pub fn kv(ui: &mut Ui, k: &str, v: &str) {
    let p = palette(theme_of(ui));
    ui.horizontal(|ui| {
        ui.label(RichText::new(k).color(p.muted).size(12.0));
        ui.add_space(4.0);
        ui.label(RichText::new(v).size(12.5));
    });
}

pub fn primary(ui: &mut Ui, label: &str) -> Response {
    let p = palette(theme_of(ui));
    ui.add(
        egui::Button::new(RichText::new(label).color(Color32::WHITE).strong())
            .fill(p.accent)
            .stroke(Stroke::NONE)
            .corner_radius(CornerRadius::same(7))
            .min_size(Vec2::new(0.0, 28.0)),
    )
}

pub fn ghost(ui: &mut Ui, label: &str) -> Response {
    let p = palette(theme_of(ui));
    ui.add(
        egui::Button::new(RichText::new(label).color(p.text))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(CornerRadius::same(7))
            .min_size(Vec2::new(0.0, 26.0)),
    )
}

pub fn danger_button(ui: &mut Ui, label: &str) -> Response {
    let p = palette(theme_of(ui));
    ui.add(
        egui::Button::new(RichText::new(label).color(p.danger))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::new(1.0, p.danger.gamma_multiply(0.5)))
            .corner_radius(CornerRadius::same(7))
            .min_size(Vec2::new(0.0, 26.0)),
    )
}

pub fn empty_state(ui: &mut Ui, title: &str, body: &str, action: Option<&str>) -> bool {
    let p = palette(theme_of(ui));
    let mut clicked = false;
    let block_w = ui.available_width().min(640.0);
    ui.vertical_centered(|ui| {
        ui.add_space(40.0);
        ui.allocate_ui_with_layout(
            egui::vec2(block_w, ui.available_height().max(120.0)),
            egui::Layout::top_down(egui::Align::Center),
            |ui| {
                illustration(ui, egui::vec2(220.0, 150.0));
                ui.add_space(10.0);
                ui.label(RichText::new(title).size(19.0).color(p.text));
                ui.add_space(6.0);
                ui.add(egui::Label::new(RichText::new(body).size(13.5).color(p.muted)).wrap().halign(egui::Align::Center));
                ui.add_space(14.0);
                if let Some(a) = action {
                    clicked = primary(ui, a).clicked();
                }
            },
        );
    });
    clicked
}

pub fn dialog_title(ui: &mut Ui, title: &str, subtitle: &str) {
    let p = palette(theme_of(ui));
    ui.label(RichText::new(title).size(19.0).strong());
    if !subtitle.is_empty() {
        ui.label(RichText::new(subtitle).size(12.5).color(p.muted));
    }
    ui.add_space(6.0);
    hsep(ui);
}

