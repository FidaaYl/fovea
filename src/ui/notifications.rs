use eframe::egui::{self, Align2, Color32, CornerRadius, Frame, Margin, Stroke, Vec2};

use crate::models::{AppNotification, ToastKind};
use crate::ui::theme::ThemeTokens;

/// Render subtle non-intrusive toast notifications stacked at the bottom-right corner.
pub fn show_notifications(
    ctx: &egui::Context,
    notifications: &mut Vec<AppNotification>,
    bottom_offset: f32,
    tokens: &ThemeTokens,
) {
    notifications.retain(|n| !n.is_expired());
    if notifications.is_empty() {
        return;
    }

    ctx.request_repaint_after(std::time::Duration::from_millis(250));

    let mut y_offset = -bottom_offset - 12.0;
    for (idx, toast) in notifications.iter().rev().take(4).enumerate() {
        let remaining = toast.duration.saturating_sub(toast.created_at.elapsed());
        let alpha = (remaining.as_secs_f32() / 0.35).clamp(0.0, 1.0);
        let accent = match toast.kind {
            ToastKind::Success => tokens.success,
            ToastKind::Warning => tokens.warning,
            ToastKind::Error => tokens.danger,
            ToastKind::Info => tokens.accent,
        };

        let bg = Color32::from_rgba_unmultiplied(
            tokens.panel_bg.r(),
            tokens.panel_bg.g(),
            tokens.panel_bg.b(),
            (242.0 * alpha) as u8,
        );
        let border = Color32::from_rgba_unmultiplied(
            tokens.border_strong.r(),
            tokens.border_strong.g(),
            tokens.border_strong.b(),
            (255.0 * alpha) as u8,
        );
        let fg = Color32::from_rgba_unmultiplied(
            tokens.text_primary.r(),
            tokens.text_primary.g(),
            tokens.text_primary.b(),
            (255.0 * alpha) as u8,
        );

        let area_resp = egui::Area::new(egui::Id::new(("fovea_toast", idx)))
            .anchor(Align2::RIGHT_BOTTOM, Vec2::new(-16.0, y_offset))
            .order(egui::Order::Tooltip)
            .interactable(false)
            .show(ctx, |ui| {
                Frame::new()
                    .fill(bg)
                    .stroke(Stroke::new(1.0_f32, border))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (dot, _) =
                                ui.allocate_exact_size(Vec2::splat(7.0), egui::Sense::hover());
                            ui.painter().circle_filled(
                                dot.center(),
                                3.2,
                                Color32::from_rgba_unmultiplied(
                                    accent.r(),
                                    accent.g(),
                                    accent.b(),
                                    (255.0 * alpha) as u8,
                                ),
                            );
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&toast.message).color(fg).size(12.0),
                                )
                                .wrap_mode(egui::TextWrapMode::Extend),
                            );
                        });
                    });
            });

        y_offset -= area_resp.response.rect.height() + 6.0;
    }
}
