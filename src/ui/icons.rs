use eframe::egui::{
    self, Color32, CornerRadius, Painter, Pos2, Rect, Response, Sense, Stroke, Vec2,
};

use crate::ui::theme::ThemeTokens;

/// Uniform custom vector icon set painted with crisp geometric strokes.
/// Guarantees razor-sharp rendering at any DPI without relying on Unicode/emoji fonts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    OpenFile,
    OpenFolder,
    Prev,
    Next,
    Play,
    Pause,
    ZoomIn,
    ZoomOut,
    Fit,
    Actual,
    Fill,
    RotateCcw,
    RotateCw,
    FlipH,
    FlipV,
    Crop,
    Sliders,
    Info,
    Filmstrip,
    Star,
    StarFilled,
    Sun,
    Moon,
    Fullscreen,
    ExitFullscreen,
    Settings,
    Search,
    Trash,
    Edit,
    Copy,
    FolderOpen,
    Save,
    Shuffle,
    Refresh,
    Close,
    Check,
    Keyboard,
}

/// Render a compact square icon button with consistent hover, active, and focus-visible states.
pub fn icon_button(
    ui: &mut egui::Ui,
    icon: Icon,
    active: bool,
    enabled: bool,
    tooltip: &str,
    tokens: &ThemeTokens,
) -> Response {
    icon_button_sized(ui, icon, active, enabled, 28.0, tooltip, tokens)
}

pub fn icon_button_sized(
    ui: &mut egui::Ui,
    icon: Icon,
    active: bool,
    enabled: bool,
    size: f32,
    tooltip: &str,
    tokens: &ThemeTokens,
) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), sense);

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let bg = if !enabled {
            Color32::TRANSPARENT
        } else if active {
            tokens.accent_soft
        } else if response.is_pointer_button_down_on() {
            tokens.surface_active
        } else if response.hovered() {
            tokens.surface_hover
        } else {
            Color32::TRANSPARENT
        };

        if bg != Color32::TRANSPARENT {
            painter.rect_filled(rect, CornerRadius::same(5), bg);
        }
        if active && enabled {
            painter.rect_stroke(
                rect,
                CornerRadius::same(5),
                Stroke::new(1.0_f32, tokens.accent.linear_multiply(0.6)),
                egui::StrokeKind::Inside,
            );
        } else if response.has_focus() && enabled {
            painter.rect_stroke(
                rect,
                CornerRadius::same(5),
                Stroke::new(1.5_f32, tokens.accent),
                egui::StrokeKind::Inside,
            );
        }

        let fg = if !enabled {
            tokens.text_muted.linear_multiply(0.55)
        } else if active || (icon == Icon::StarFilled) {
            tokens.accent
        } else if response.hovered() {
            tokens.text_primary
        } else {
            tokens.text_secondary
        };

        let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat((size * 0.56).round()));
        paint_icon(painter, icon_rect, icon, fg);
    }

    let response = if enabled && response.hovered() {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    };

    if tooltip.is_empty() {
        response
    } else {
        response.on_hover_text(tooltip)
    }
}

/// Draw the Fovea optical viewfinder brand mark inside `rect`.
pub fn paint_brand_logo(painter: &Painter, rect: Rect, tokens: &ThemeTokens) {
    let s = rect.width().min(rect.height());
    let c = rect.center();
    let r = s * 0.44;
    let frame = Rect::from_center_size(c, Vec2::splat(r * 2.0));
    painter.rect_filled(
        frame,
        CornerRadius::same((s * 0.22).round() as u8),
        Color32::from_rgb(17, 19, 24),
    );
    painter.rect_stroke(
        frame,
        CornerRadius::same((s * 0.22).round() as u8),
        Stroke::new(1.0_f32, Color32::from_rgb(52, 57, 70)),
        egui::StrokeKind::Inside,
    );

    let bracket_stroke = Stroke::new((s * 0.065).max(1.2), Color32::from_rgb(236, 238, 242));
    let m = r * 0.58;
    let arm = r * 0.28;
    // 4 clean L-brackets
    for (sx, sy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let corner = Pos2::new(c.x + sx * m, c.y + sy * m);
        painter.line_segment(
            [corner, Pos2::new(corner.x - sx * arm, corner.y)],
            bracket_stroke,
        );
        painter.line_segment(
            [corner, Pos2::new(corner.x, corner.y - sy * arm)],
            bracket_stroke,
        );
    }

    // Outer optical ring + focal dot
    painter.circle_stroke(c, r * 0.30, Stroke::new((s * 0.06).max(1.2), tokens.accent));
    painter.circle_filled(c, (r * 0.12).max(1.3), tokens.accent);
}

/// Paint any icon geometrically inside `rect`.
pub fn paint_icon(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let w = (rect.width() * 0.095).clamp(1.25, 1.8);
    let s = Stroke::new(w, color);
    let c = rect.center();
    let p = |nx: f32, ny: f32| -> Pos2 {
        Pos2::new(
            rect.left() + rect.width() * nx,
            rect.top() + rect.height() * ny,
        )
    };

    match icon {
        Icon::OpenFile => {
            // Document outline with small folded corner
            let pts = [
                p(0.22, 0.12),
                p(0.62, 0.12),
                p(0.80, 0.30),
                p(0.80, 0.88),
                p(0.22, 0.88),
                p(0.22, 0.12),
            ];
            for win in pts.windows(2) {
                painter.line_segment([win[0], win[1]], s);
            }
            painter.line_segment([p(0.62, 0.12), p(0.62, 0.30)], s);
            painter.line_segment([p(0.62, 0.30), p(0.80, 0.30)], s);
            // Tiny landscape peak inside
            painter.line_segment([p(0.32, 0.72), p(0.47, 0.54)], s);
            painter.line_segment([p(0.47, 0.54), p(0.58, 0.66)], s);
            painter.line_segment([p(0.58, 0.66), p(0.68, 0.58)], s);
        }
        Icon::OpenFolder | Icon::FolderOpen => {
            let pts = [
                p(0.10, 0.28),
                p(0.10, 0.82),
                p(0.90, 0.82),
                p(0.90, 0.36),
                p(0.48, 0.36),
                p(0.38, 0.22),
                p(0.14, 0.22),
                p(0.10, 0.28),
            ];
            for win in pts.windows(2) {
                painter.line_segment([win[0], win[1]], s);
            }
        }
        Icon::Prev => {
            painter.line_segment([p(0.64, 0.20), p(0.34, 0.50)], s);
            painter.line_segment([p(0.34, 0.50), p(0.64, 0.80)], s);
        }
        Icon::Next => {
            painter.line_segment([p(0.36, 0.20), p(0.66, 0.50)], s);
            painter.line_segment([p(0.66, 0.50), p(0.36, 0.80)], s);
        }
        Icon::Play => {
            let tri = vec![p(0.30, 0.18), p(0.80, 0.50), p(0.30, 0.82)];
            painter.add(egui::Shape::convex_polygon(tri, color, Stroke::NONE));
        }
        Icon::Pause => {
            painter.line_segment([p(0.35, 0.22), p(0.35, 0.78)], Stroke::new(w * 1.4, color));
            painter.line_segment([p(0.65, 0.22), p(0.65, 0.78)], Stroke::new(w * 1.4, color));
        }
        Icon::ZoomIn => {
            let cc = p(0.44, 0.44);
            let rr = rect.width() * 0.28;
            painter.circle_stroke(cc, rr, s);
            painter.line_segment([p(0.65, 0.65), p(0.88, 0.88)], s);
            painter.line_segment([p(0.33, 0.44), p(0.55, 0.44)], s);
            painter.line_segment([p(0.44, 0.33), p(0.44, 0.55)], s);
        }
        Icon::ZoomOut => {
            let cc = p(0.44, 0.44);
            let rr = rect.width() * 0.28;
            painter.circle_stroke(cc, rr, s);
            painter.line_segment([p(0.65, 0.65), p(0.88, 0.88)], s);
            painter.line_segment([p(0.33, 0.44), p(0.55, 0.44)], s);
        }
        Icon::Fit => {
            // Corner brackets framing window
            painter.line_segment([p(0.14, 0.34), p(0.14, 0.14)], s);
            painter.line_segment([p(0.14, 0.14), p(0.34, 0.14)], s);
            painter.line_segment([p(0.66, 0.14), p(0.86, 0.14)], s);
            painter.line_segment([p(0.86, 0.14), p(0.86, 0.34)], s);
            painter.line_segment([p(0.86, 0.66), p(0.86, 0.86)], s);
            painter.line_segment([p(0.86, 0.86), p(0.66, 0.86)], s);
            painter.line_segment([p(0.34, 0.86), p(0.14, 0.86)], s);
            painter.line_segment([p(0.14, 0.86), p(0.14, 0.66)], s);
            let inner = Rect::from_min_max(p(0.34, 0.34), p(0.66, 0.66));
            painter.rect_stroke(inner, CornerRadius::same(1), s, egui::StrokeKind::Middle);
        }
        Icon::Actual => {
            // Crisp 1:1 mark
            painter.line_segment([p(0.22, 0.28), p(0.28, 0.22)], s);
            painter.line_segment([p(0.28, 0.22), p(0.28, 0.78)], s);
            painter.line_segment([p(0.66, 0.28), p(0.72, 0.22)], s);
            painter.line_segment([p(0.72, 0.22), p(0.72, 0.78)], s);
            painter.circle_filled(p(0.50, 0.38), w * 0.65, color);
            painter.circle_filled(p(0.50, 0.62), w * 0.65, color);
        }
        Icon::Fill => {
            let r = Rect::from_min_max(p(0.14, 0.20), p(0.86, 0.80));
            painter.rect_stroke(r, CornerRadius::same(2), s, egui::StrokeKind::Middle);
            painter.line_segment([p(0.28, 0.50), p(0.72, 0.50)], s);
            painter.line_segment([p(0.28, 0.50), p(0.38, 0.38)], s);
            painter.line_segment([p(0.28, 0.50), p(0.38, 0.62)], s);
            painter.line_segment([p(0.72, 0.50), p(0.62, 0.38)], s);
            painter.line_segment([p(0.72, 0.50), p(0.62, 0.62)], s);
        }
        Icon::RotateCcw => {
            draw_arc(painter, c, rect.width() * 0.33, -0.4, 4.1, 18, s);
            painter.line_segment([p(0.20, 0.16), p(0.20, 0.42)], s);
            painter.line_segment([p(0.20, 0.42), p(0.44, 0.38)], s);
        }
        Icon::RotateCw => {
            draw_arc(painter, c, rect.width() * 0.33, -2.6, 1.9, 18, s);
            painter.line_segment([p(0.80, 0.16), p(0.80, 0.42)], s);
            painter.line_segment([p(0.80, 0.42), p(0.56, 0.38)], s);
        }
        Icon::FlipH => {
            painter.line_segment(
                [p(0.50, 0.14), p(0.50, 0.86)],
                Stroke::new(w * 0.9, color.linear_multiply(0.65)),
            );
            let l = vec![p(0.14, 0.72), p(0.38, 0.28), p(0.38, 0.72)];
            let r = vec![p(0.86, 0.72), p(0.62, 0.28), p(0.62, 0.72)];
            painter.add(egui::Shape::convex_polygon(l, color, Stroke::NONE));
            painter.add(egui::Shape::closed_line(r, s));
        }
        Icon::FlipV => {
            painter.line_segment(
                [p(0.14, 0.50), p(0.86, 0.50)],
                Stroke::new(w * 0.9, color.linear_multiply(0.65)),
            );
            let t = vec![p(0.28, 0.38), p(0.72, 0.38), p(0.50, 0.14)];
            let b = vec![p(0.28, 0.62), p(0.72, 0.62), p(0.50, 0.86)];
            painter.add(egui::Shape::convex_polygon(t, color, Stroke::NONE));
            painter.add(egui::Shape::closed_line(b, s));
        }
        Icon::Crop => {
            painter.line_segment([p(0.28, 0.10), p(0.28, 0.72)], s);
            painter.line_segment([p(0.28, 0.72), p(0.90, 0.72)], s);
            painter.line_segment([p(0.10, 0.28), p(0.72, 0.28)], s);
            painter.line_segment([p(0.72, 0.28), p(0.72, 0.90)], s);
        }
        Icon::Sliders => {
            for (ny, kx) in [(0.26, 0.34), (0.50, 0.66), (0.74, 0.44)] {
                painter.line_segment([p(0.14, ny), p(0.86, ny)], s);
                painter.circle_filled(p(kx, ny), rect.width() * 0.095, color);
            }
        }
        Icon::Info => {
            painter.circle_stroke(c, rect.width() * 0.39, s);
            painter.circle_filled(p(0.50, 0.32), w * 0.65, color);
            painter.line_segment([p(0.50, 0.46), p(0.50, 0.72)], s);
        }
        Icon::Filmstrip => {
            let outer = Rect::from_min_max(p(0.10, 0.20), p(0.90, 0.80));
            painter.rect_stroke(outer, CornerRadius::same(2), s, egui::StrokeKind::Middle);
            painter.line_segment([p(0.10, 0.56), p(0.90, 0.56)], s);
            painter.line_segment([p(0.37, 0.56), p(0.37, 0.80)], s);
            painter.line_segment([p(0.63, 0.56), p(0.63, 0.80)], s);
        }
        Icon::Star | Icon::StarFilled => {
            let mut pts = Vec::with_capacity(10);
            let outer_r = rect.width() * 0.41;
            let inner_r = outer_r * 0.44;
            for i in 0..10 {
                let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                let rr = if i % 2 == 0 { outer_r } else { inner_r };
                pts.push(Pos2::new(c.x + rr * angle.cos(), c.y + rr * angle.sin()));
            }
            if icon == Icon::StarFilled {
                painter.add(egui::Shape::convex_polygon(
                    pts[0..10].to_vec(),
                    color,
                    Stroke::NONE,
                ));
                // Fill center star cleanly with triangles (concave polygon fix)
                for i in 0..10 {
                    let a = pts[i];
                    let b = pts[(i + 1) % 10];
                    painter.add(egui::Shape::convex_polygon(
                        vec![c, a, b],
                        color,
                        Stroke::NONE,
                    ));
                }
            } else {
                painter.add(egui::Shape::closed_line(pts, s));
            }
        }
        Icon::Sun => {
            painter.circle_stroke(c, rect.width() * 0.20, s);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                let p1 = Pos2::new(
                    c.x + rect.width() * 0.30 * a.cos(),
                    c.y + rect.width() * 0.30 * a.sin(),
                );
                let p2 = Pos2::new(
                    c.x + rect.width() * 0.42 * a.cos(),
                    c.y + rect.width() * 0.42 * a.sin(),
                );
                painter.line_segment([p1, p2], s);
            }
        }
        Icon::Moon => {
            draw_arc(painter, c, rect.width() * 0.36, 0.7, 5.2, 18, s);
            draw_arc(
                painter,
                Pos2::new(c.x + rect.width() * 0.16, c.y - rect.width() * 0.10),
                rect.width() * 0.28,
                1.1,
                4.9,
                16,
                s,
            );
        }
        Icon::Fullscreen => {
            painter.line_segment([p(0.16, 0.40), p(0.16, 0.16)], s);
            painter.line_segment([p(0.16, 0.16), p(0.40, 0.16)], s);
            painter.line_segment([p(0.60, 0.16), p(0.84, 0.16)], s);
            painter.line_segment([p(0.84, 0.16), p(0.84, 0.40)], s);
            painter.line_segment([p(0.84, 0.60), p(0.84, 0.84)], s);
            painter.line_segment([p(0.84, 0.84), p(0.60, 0.84)], s);
            painter.line_segment([p(0.40, 0.84), p(0.16, 0.84)], s);
            painter.line_segment([p(0.16, 0.84), p(0.16, 0.60)], s);
        }
        Icon::ExitFullscreen => {
            painter.line_segment([p(0.38, 0.16), p(0.38, 0.38)], s);
            painter.line_segment([p(0.38, 0.38), p(0.16, 0.38)], s);
            painter.line_segment([p(0.62, 0.16), p(0.62, 0.38)], s);
            painter.line_segment([p(0.62, 0.38), p(0.84, 0.38)], s);
            painter.line_segment([p(0.62, 0.84), p(0.62, 0.62)], s);
            painter.line_segment([p(0.62, 0.62), p(0.84, 0.62)], s);
            painter.line_segment([p(0.38, 0.84), p(0.38, 0.62)], s);
            painter.line_segment([p(0.38, 0.62), p(0.16, 0.62)], s);
        }
        Icon::Settings => {
            painter.circle_stroke(c, rect.width() * 0.18, s);
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::PI / 3.0;
                let p1 = Pos2::new(
                    c.x + rect.width() * 0.25 * a.cos(),
                    c.y + rect.width() * 0.25 * a.sin(),
                );
                let p2 = Pos2::new(
                    c.x + rect.width() * 0.40 * a.cos(),
                    c.y + rect.width() * 0.40 * a.sin(),
                );
                painter.line_segment([p1, p2], Stroke::new(w * 1.15, color));
            }
            painter.circle_stroke(c, rect.width() * 0.29, Stroke::new(w * 0.9, color));
        }
        Icon::Search => {
            painter.circle_stroke(p(0.43, 0.43), rect.width() * 0.28, s);
            painter.line_segment([p(0.64, 0.64), p(0.87, 0.87)], s);
        }
        Icon::Trash => {
            painter.line_segment([p(0.18, 0.28), p(0.82, 0.28)], s);
            painter.line_segment([p(0.38, 0.28), p(0.40, 0.16)], s);
            painter.line_segment([p(0.40, 0.16), p(0.60, 0.16)], s);
            painter.line_segment([p(0.60, 0.16), p(0.62, 0.28)], s);
            let pts = [p(0.26, 0.28), p(0.30, 0.84), p(0.70, 0.84), p(0.74, 0.28)];
            for win in pts.windows(2) {
                painter.line_segment([win[0], win[1]], s);
            }
            painter.line_segment([p(0.43, 0.42), p(0.43, 0.72)], s);
            painter.line_segment([p(0.57, 0.42), p(0.57, 0.72)], s);
        }
        Icon::Edit => {
            painter.line_segment([p(0.20, 0.82), p(0.26, 0.60)], s);
            painter.line_segment([p(0.26, 0.60), p(0.72, 0.14)], s);
            painter.line_segment([p(0.72, 0.14), p(0.86, 0.28)], s);
            painter.line_segment([p(0.86, 0.28), p(0.40, 0.74)], s);
            painter.line_segment([p(0.40, 0.74), p(0.20, 0.82)], s);
        }
        Icon::Copy => {
            let back = Rect::from_min_max(p(0.18, 0.14), p(0.66, 0.68));
            let front = Rect::from_min_max(p(0.34, 0.30), p(0.82, 0.86));
            painter.line_segment([back.left_top(), back.right_top()], s);
            painter.line_segment([back.left_top(), back.left_bottom()], s);
            painter.rect_stroke(front, CornerRadius::same(2), s, egui::StrokeKind::Middle);
        }
        Icon::Save => {
            let outer = Rect::from_min_max(p(0.16, 0.16), p(0.84, 0.84));
            painter.rect_stroke(outer, CornerRadius::same(2), s, egui::StrokeKind::Middle);
            let slot = Rect::from_min_max(p(0.32, 0.16), p(0.68, 0.40));
            painter.rect_stroke(slot, CornerRadius::same(1), s, egui::StrokeKind::Middle);
            let label = Rect::from_min_max(p(0.28, 0.56), p(0.72, 0.84));
            painter.rect_stroke(label, CornerRadius::same(1), s, egui::StrokeKind::Middle);
        }
        Icon::Shuffle => {
            painter.line_segment([p(0.16, 0.30), p(0.36, 0.30)], s);
            painter.line_segment([p(0.36, 0.30), p(0.64, 0.70)], s);
            painter.line_segment([p(0.64, 0.70), p(0.84, 0.70)], s);
            painter.line_segment([p(0.16, 0.70), p(0.36, 0.70)], s);
            painter.line_segment([p(0.36, 0.70), p(0.64, 0.30)], s);
            painter.line_segment([p(0.64, 0.30), p(0.84, 0.30)], s);
            painter.line_segment([p(0.74, 0.20), p(0.84, 0.30)], s);
            painter.line_segment([p(0.74, 0.40), p(0.84, 0.30)], s);
            painter.line_segment([p(0.74, 0.60), p(0.84, 0.70)], s);
            painter.line_segment([p(0.74, 0.80), p(0.84, 0.70)], s);
        }
        Icon::Refresh => {
            draw_arc(painter, c, rect.width() * 0.34, 0.4, 5.2, 18, s);
            painter.line_segment([p(0.78, 0.22), p(0.78, 0.44)], s);
            painter.line_segment([p(0.78, 0.44), p(0.56, 0.40)], s);
        }
        Icon::Close => {
            painter.line_segment([p(0.24, 0.24), p(0.76, 0.76)], s);
            painter.line_segment([p(0.76, 0.24), p(0.24, 0.76)], s);
        }
        Icon::Check => {
            painter.line_segment([p(0.18, 0.52), p(0.42, 0.76)], s);
            painter.line_segment([p(0.42, 0.76), p(0.84, 0.26)], s);
        }
        Icon::Keyboard => {
            let r = Rect::from_min_max(p(0.10, 0.26), p(0.90, 0.74));
            painter.rect_stroke(r, CornerRadius::same(2), s, egui::StrokeKind::Middle);
            for kx in [0.26, 0.42, 0.58, 0.74] {
                painter.circle_filled(p(kx, 0.44), w * 0.55, color);
            }
            painter.line_segment([p(0.30, 0.60), p(0.70, 0.60)], s);
        }
    }
}

fn draw_arc(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    start: f32,
    end: f32,
    steps: usize,
    stroke: Stroke,
) {
    let mut pts = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = start + (end - start) * t;
        pts.push(Pos2::new(
            center.x + radius * a.cos(),
            center.y + radius * a.sin(),
        ));
    }
    painter.add(egui::Shape::line(pts, stroke));
}
