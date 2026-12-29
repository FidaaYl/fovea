use eframe::egui::{self, Color32, CornerRadius, Margin, Stroke, Vec2, Visuals};

use crate::models::ThemeMode;

/// Centralized design tokens for Fovea ("Obsidian Studio" & "Gallery Paper").
#[derive(Debug, Clone, Copy)]
pub struct ThemeTokens {
    pub is_dark: bool,
    pub canvas_bg: Color32,
    pub chrome_bg: Color32,
    pub panel_bg: Color32,
    pub surface_hover: Color32,
    pub surface_active: Color32,
    pub input_bg: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_soft: Color32,
    pub danger: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub checker_a: Color32,
    pub checker_b: Color32,
    pub scrim: Color32,
}

impl ThemeTokens {
    pub fn dark() -> Self {
        Self {
            is_dark: true,
            canvas_bg: Color32::from_rgb(14, 15, 18),
            chrome_bg: Color32::from_rgb(20, 22, 27),
            panel_bg: Color32::from_rgb(23, 25, 31),
            surface_hover: Color32::from_rgb(33, 36, 44),
            surface_active: Color32::from_rgb(42, 46, 56),
            input_bg: Color32::from_rgb(16, 17, 21),
            border: Color32::from_rgb(38, 42, 52),
            border_strong: Color32::from_rgb(56, 62, 76),
            text_primary: Color32::from_rgb(236, 238, 242),
            text_secondary: Color32::from_rgb(160, 167, 180),
            text_muted: Color32::from_rgb(104, 111, 125),
            accent: Color32::from_rgb(224, 122, 71),
            accent_hover: Color32::from_rgb(235, 138, 89),
            accent_soft: Color32::from_rgba_unmultiplied(224, 122, 71, 38),
            danger: Color32::from_rgb(224, 82, 82),
            success: Color32::from_rgb(76, 168, 115),
            warning: Color32::from_rgb(226, 171, 74),
            checker_a: Color32::from_rgb(26, 29, 36),
            checker_b: Color32::from_rgb(36, 40, 49),
            scrim: Color32::from_rgba_unmultiplied(0, 0, 0, 155),
        }
    }

    pub fn light() -> Self {
        Self {
            is_dark: false,
            canvas_bg: Color32::from_rgb(234, 236, 240),
            chrome_bg: Color32::from_rgb(248, 249, 251),
            panel_bg: Color32::from_rgb(244, 245, 248),
            surface_hover: Color32::from_rgb(231, 234, 240),
            surface_active: Color32::from_rgb(219, 223, 231),
            input_bg: Color32::from_rgb(255, 255, 255),
            border: Color32::from_rgb(214, 219, 227),
            border_strong: Color32::from_rgb(184, 191, 204),
            text_primary: Color32::from_rgb(22, 24, 29),
            text_secondary: Color32::from_rgb(84, 92, 107),
            text_muted: Color32::from_rgb(126, 134, 149),
            accent: Color32::from_rgb(201, 95, 44),
            accent_hover: Color32::from_rgb(182, 82, 34),
            accent_soft: Color32::from_rgba_unmultiplied(201, 95, 44, 30),
            danger: Color32::from_rgb(198, 56, 56),
            success: Color32::from_rgb(44, 136, 86),
            warning: Color32::from_rgb(186, 126, 26),
            checker_a: Color32::from_rgb(226, 229, 234),
            checker_b: Color32::from_rgb(245, 246, 248),
            scrim: Color32::from_rgba_unmultiplied(12, 14, 18, 120),
        }
    }

    pub fn from_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self::dark(),
            ThemeMode::Light => Self::light(),
            ThemeMode::System => {
                if detect_system_dark_mode() {
                    Self::dark()
                } else {
                    Self::light()
                }
            }
        }
    }

    /// Apply Fovea's typography, spacing, and surface tokens to the `egui::Context`.
    pub fn apply(&self, ctx: &egui::Context) {
        let mut style = (*ctx.style()).clone();

        style.spacing.item_spacing = Vec2::new(6.0, 6.0);
        style.spacing.button_padding = Vec2::new(8.0, 4.0);
        style.spacing.window_margin = Margin::same(12);
        style.spacing.interact_size = Vec2::new(26.0, 26.0);
        style.spacing.menu_margin = Margin::same(6);
        style.spacing.scroll.bar_width = 7.0;
        style.spacing.scroll.floating = true;
        style.spacing.slider_rail_height = 4.0;
        style.spacing.slider_width = 160.0;

        let mut visuals = if self.is_dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };

        visuals.panel_fill = self.panel_bg;
        visuals.window_fill = self.panel_bg;
        visuals.extreme_bg_color = self.input_bg;
        visuals.faint_bg_color = self.surface_hover;
        visuals.override_text_color = Some(self.text_primary);
        visuals.hyperlink_color = self.accent;
        visuals.warn_fg_color = self.warning;
        visuals.error_fg_color = self.danger;

        visuals.selection.bg_fill = self.accent_soft;
        visuals.selection.stroke = Stroke::new(1.0_f32, self.accent);

        visuals.window_corner_radius = CornerRadius::same(8);
        visuals.menu_corner_radius = CornerRadius::same(6);
        visuals.window_stroke = Stroke::new(1.0_f32, self.border_strong);

        visuals.widgets.noninteractive.bg_fill = self.panel_bg;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, self.border);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, self.text_secondary);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(5);

        visuals.widgets.inactive.bg_fill = self.surface_hover;
        visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, self.border_strong);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(5);

        visuals.widgets.hovered.bg_fill = self.surface_hover;
        visuals.widgets.hovered.weak_bg_fill = self.surface_hover;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, self.border_strong);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(5);

        visuals.widgets.active.bg_fill = self.surface_active;
        visuals.widgets.active.weak_bg_fill = self.surface_active;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, self.accent);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        visuals.widgets.active.corner_radius = CornerRadius::same(5);

        visuals.widgets.open.bg_fill = self.surface_active;
        visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, self.border_strong);
        visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        visuals.widgets.open.corner_radius = CornerRadius::same(5);

        style.visuals = visuals;

        // Refined compact desktop typography scale
        style
            .text_styles
            .insert(egui::TextStyle::Small, egui::FontId::proportional(11.0));
        style
            .text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(12.5));
        style
            .text_styles
            .insert(egui::TextStyle::Button, egui::FontId::proportional(12.0));
        style
            .text_styles
            .insert(egui::TextStyle::Heading, egui::FontId::proportional(16.0));
        style
            .text_styles
            .insert(egui::TextStyle::Monospace, egui::FontId::monospace(11.5));

        ctx.set_style(style);
    }
}

/// Detect Windows system dark/light app theme preference via registry (zero extra dependencies).
pub fn detect_system_dark_mode() -> bool {
    #[cfg(target_os = "windows")]
    {
        if let Ok(output) = std::process::Command::new("reg")
            .args([
                "query",
                r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                "/v",
                "AppsUseLightTheme",
            ])
            .output()
        {
            let stdout = String::from_utf8_lossy(&output.stdout);
            if stdout.contains("0x1") {
                return false;
            }
            if stdout.contains("0x0") {
                return true;
            }
        }
        true
    }
    #[cfg(not(target_os = "windows"))]
    {
        true
    }
}

/// Draw a sleek vertical hairline divider used in toolbars.
pub fn toolbar_divider(ui: &mut egui::Ui, tokens: &ThemeTokens) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(7.0, 18.0), egui::Sense::hover());
    ui.painter().line_segment(
        [
            egui::pos2(rect.center().x, rect.top() + 2.0),
            egui::pos2(rect.center().x, rect.bottom() - 2.0),
        ],
        Stroke::new(1.0_f32, tokens.border),
    );
}
