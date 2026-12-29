use std::path::PathBuf;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Frame, Margin, Pos2, Rect, RichText, Sense,
    Stroke, TextureHandle, Vec2,
};

use crate::config::ShortcutMap;
use crate::models::{CanvasBackground, CropRect, ViewState, ZoomMode};
use crate::ui::AppCommand;
use crate::ui::context_menu::show_context_menu;
use crate::ui::icons::paint_brand_logo;
use crate::ui::theme::ThemeTokens;

pub struct CanvasView<'a> {
    pub texture: Option<&'a TextureHandle>,
    pub has_alpha: bool,
    pub view_state: &'a mut ViewState,
    pub canvas_background: CanvasBackground,
    pub is_loading: bool,
    pub error_message: Option<&'a str>,
    pub current_path: Option<&'a PathBuf>,
    pub is_favorite: bool,
    pub recent_files: &'a [PathBuf],
    pub wheel_navigates: bool,
    pub crop_mode: bool,
    pub crop_rect: &'a mut Option<CropRect>,
    pub crop_aspect: Option<f32>,
    pub drag_hovering: bool,
    pub shortcuts: &'a ShortcutMap,
    pub active_image_dims: Option<(u32, u32)>,
}

/// Render the central image viewport, including pan/zoom-around-cursor, transparency checkerboard,
/// optional pixel grid, crop overlay, empty state, and error state.
pub fn show_canvas(
    ctx: &egui::Context,
    view: &mut CanvasView<'_>,
    tokens: &ThemeTokens,
    cmds: &mut Vec<AppCommand>,
) {
    let base_bg = match view.canvas_background {
        CanvasBackground::Checkerboard => tokens.canvas_bg,
        CanvasBackground::Dark => Color32::from_rgb(14, 15, 18),
        CanvasBackground::MidGray => Color32::from_rgb(118, 118, 118),
        CanvasBackground::Light => Color32::from_rgb(238, 240, 244),
        CanvasBackground::Black => Color32::from_rgb(0, 0, 0),
    };

    let frame = Frame::new().fill(base_bg).inner_margin(Margin::ZERO);

    egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
        let viewport = ui.max_rect();
        let response = ui.allocate_rect(viewport, Sense::click_and_drag());

        // Right-click context menu
        response.context_menu(|ui| {
            show_context_menu(
                ui,
                view.texture.is_some(),
                view.is_favorite,
                view.canvas_background,
                view.shortcuts,
                cmds,
            );
        });

        if let Some(tex) = view.texture {
            let tex_size = tex.size_vec2();
            if tex_size.x > 0.0 && tex_size.y > 0.0 {
                // Compute zoom scale for active ZoomMode
                let fit_scale =
                    compute_mode_scale(viewport.size(), tex_size, view.view_state.zoom_mode);
                if view.view_state.zoom_mode != ZoomMode::Custom {
                    view.view_state.zoom_factor = fit_scale;
                }

                // Mouse-wheel zoom centered around cursor (or navigation when configured)
                if response.hovered() && !view.crop_mode {
                    let scroll_y = ui.input(|i| i.smooth_scroll_delta.y);
                    let mods = ui.input(|i| i.modifiers);
                    if scroll_y.abs() > 0.1 {
                        if view.wheel_navigates && !mods.ctrl {
                            if scroll_y > 0.0 {
                                cmds.push(AppCommand::PrevImage);
                            } else {
                                cmds.push(AppCommand::NextImage);
                            }
                        } else {
                            let pointer = ui
                                .input(|i| i.pointer.hover_pos())
                                .unwrap_or_else(|| viewport.center());
                            let old_zoom = view.view_state.zoom_factor.max(0.01);
                            let factor = (1.0 + scroll_y * 0.0022).clamp(0.75, 1.35);
                            let new_zoom = (old_zoom * factor).clamp(0.05, 32.0);
                            let ratio = new_zoom / old_zoom;

                            let center = viewport.center();
                            let cur_pan = Vec2::new(
                                view.view_state.pan_offset[0],
                                view.view_state.pan_offset[1],
                            );
                            let rel = pointer - (center + cur_pan);
                            let new_pan = cur_pan + rel * (1.0 - ratio);

                            view.view_state.zoom_mode = ZoomMode::Custom;
                            view.view_state.zoom_factor = new_zoom;
                            view.view_state.pan_offset = [new_pan.x, new_pan.y];
                        }
                    }
                }

                // Double-click toggles Fit ↔ 100%
                if response.double_clicked() && !view.crop_mode {
                    if view.view_state.zoom_mode == ZoomMode::Actual {
                        cmds.push(AppCommand::ZoomFit);
                    } else {
                        cmds.push(AppCommand::ZoomActual);
                    }
                }

                // Panning with left drag when not cropping
                if !view.crop_mode && response.dragged_by(egui::PointerButton::Primary) {
                    let delta = response.drag_delta();
                    view.view_state.pan_offset[0] += delta.x;
                    view.view_state.pan_offset[1] += delta.y;
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                } else if !view.crop_mode
                    && response.hovered()
                    && (view.view_state.zoom_factor > fit_scale + 0.02
                        || view.view_state.zoom_mode == ZoomMode::Custom
                        || view.view_state.zoom_mode == ZoomMode::Fill)
                {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                }

                // Clamp pan lightly so image never gets completely lost off-screen
                let draw_size = tex_size * view.view_state.zoom_factor;
                let max_pan_x = (draw_size.x * 0.5 + viewport.width() * 0.35).max(0.0);
                let max_pan_y = (draw_size.y * 0.5 + viewport.height() * 0.35).max(0.0);
                view.view_state.pan_offset[0] =
                    view.view_state.pan_offset[0].clamp(-max_pan_x, max_pan_x);
                view.view_state.pan_offset[1] =
                    view.view_state.pan_offset[1].clamp(-max_pan_y, max_pan_y);

                let center = viewport.center()
                    + Vec2::new(view.view_state.pan_offset[0], view.view_state.pan_offset[1]);
                let img_rect = Rect::from_center_size(center, draw_size);

                let painter = ui.painter_at(viewport);

                // Subtle transparency checkerboard behind image when alpha is present or selected
                if view.canvas_background == CanvasBackground::Checkerboard && view.has_alpha {
                    draw_checkerboard(&painter, img_rect.intersect(viewport), 12.0, tokens);
                }

                // Smooth cross-fade tint
                let tint = Color32::from_rgba_unmultiplied(
                    255,
                    255,
                    255,
                    (view.view_state.fade_alpha.clamp(0.0, 1.0) * 255.0) as u8,
                );

                painter.image(
                    tex.id(),
                    img_rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    tint,
                );

                // Crisp pixel grid when zoomed in >= 800%
                if view.view_state.show_pixel_grid && view.view_state.zoom_factor >= 8.0 {
                    draw_pixel_grid(&painter, img_rect, viewport, view.view_state.zoom_factor);
                }

                // Interactive crop overlay
                if view.crop_mode {
                    let crop = view.crop_rect.get_or_insert_with(CropRect::default);
                    draw_and_interact_crop(
                        ui,
                        &painter,
                        img_rect,
                        crop,
                        view.crop_aspect,
                        tokens,
                        cmds,
                    );
                }
            }
        } else if view.is_loading {
            ui.centered_and_justified(|ui| {
                ui.vertical_centered(|ui| {
                    ui.spinner();
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("Loading image…")
                            .size(13.0)
                            .color(tokens.text_secondary),
                    );
                });
            });
        } else if let Some(err) = view.error_message {
            show_error_state(ui, err, view.current_path, tokens, cmds);
        } else {
            show_empty_state(ui, view.recent_files, tokens, cmds);
        }

        // Subtle drag-and-drop overlay
        if view.drag_hovering {
            let painter = ui.painter_at(viewport);
            painter.rect_filled(
                viewport,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(
                    tokens.accent.r(),
                    tokens.accent.g(),
                    tokens.accent.b(),
                    28,
                ),
            );
            let inner = viewport.shrink(18.0);
            painter.rect_stroke(
                inner,
                CornerRadius::same(10),
                Stroke::new(2.0_f32, tokens.accent),
                egui::StrokeKind::Inside,
            );
            painter.text(
                viewport.center(),
                Align2::CENTER_CENTER,
                "Drop image to open",
                FontId::proportional(20.0),
                tokens.text_primary,
            );
        }

        let _ = view.active_image_dims;
    });
}

fn compute_mode_scale(viewport: Vec2, tex_size: Vec2, mode: ZoomMode) -> f32 {
    let pad = 28.0;
    let avail_w = (viewport.x - pad).max(64.0);
    let avail_h = (viewport.y - pad).max(64.0);
    match mode {
        ZoomMode::Fit | ZoomMode::Custom => {
            (avail_w / tex_size.x).min(avail_h / tex_size.y).min(1.0)
        }
        ZoomMode::Fill => (viewport.x / tex_size.x).max(viewport.y / tex_size.y),
        ZoomMode::FitWidth => avail_w / tex_size.x,
        ZoomMode::FitHeight => avail_h / tex_size.y,
        ZoomMode::Actual => 1.0,
    }
}

fn draw_checkerboard(painter: &egui::Painter, rect: Rect, tile: f32, tokens: &ThemeTokens) {
    if !rect.is_positive() {
        return;
    }
    painter.rect_filled(rect, CornerRadius::ZERO, tokens.checker_a);
    let cols = (rect.width() / tile).ceil() as i32;
    let rows = (rect.height() / tile).ceil() as i32;
    for r in 0..rows {
        for c in 0..cols {
            if (r + c) % 2 == 0 {
                continue;
            }
            let x0 = rect.left() + c as f32 * tile;
            let y0 = rect.top() + r as f32 * tile;
            let x1 = (x0 + tile).min(rect.right());
            let y1 = (y0 + tile).min(rect.bottom());
            painter.rect_filled(
                Rect::from_min_max(Pos2::new(x0, y0), Pos2::new(x1, y1)),
                CornerRadius::ZERO,
                tokens.checker_b,
            );
        }
    }
}

fn draw_pixel_grid(painter: &egui::Painter, img_rect: Rect, viewport: Rect, zoom: f32) {
    let vis = img_rect.intersect(viewport);
    if !vis.is_positive() {
        return;
    }
    let stroke = Stroke::new(0.5_f32, Color32::from_rgba_unmultiplied(128, 128, 128, 70));
    let start_x = ((vis.left() - img_rect.left()) / zoom).floor() as i32;
    let end_x = ((vis.right() - img_rect.left()) / zoom).ceil() as i32;
    for x in start_x..=end_x {
        let px = img_rect.left() + x as f32 * zoom;
        painter.line_segment(
            [Pos2::new(px, vis.top()), Pos2::new(px, vis.bottom())],
            stroke,
        );
    }
    let start_y = ((vis.top() - img_rect.top()) / zoom).floor() as i32;
    let end_y = ((vis.bottom() - img_rect.top()) / zoom).ceil() as i32;
    for y in start_y..=end_y {
        let py = img_rect.top() + y as f32 * zoom;
        painter.line_segment(
            [Pos2::new(vis.left(), py), Pos2::new(vis.right(), py)],
            stroke,
        );
    }
}

fn draw_and_interact_crop(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    img_rect: Rect,
    crop: &mut CropRect,
    aspect: Option<f32>,
    tokens: &ThemeTokens,
    cmds: &mut Vec<AppCommand>,
) {
    let c = crop.clamped();
    let crop_rect = Rect::from_min_size(
        Pos2::new(
            img_rect.left() + c.x * img_rect.width(),
            img_rect.top() + c.y * img_rect.height(),
        ),
        Vec2::new(c.width * img_rect.width(), c.height * img_rect.height()),
    );

    // Scrim outside crop rectangle (4 strips)
    let scrim = Color32::from_rgba_unmultiplied(0, 0, 0, 145);
    painter.rect_filled(
        Rect::from_min_max(img_rect.min, Pos2::new(img_rect.right(), crop_rect.top())),
        CornerRadius::ZERO,
        scrim,
    );
    painter.rect_filled(
        Rect::from_min_max(Pos2::new(img_rect.left(), crop_rect.bottom()), img_rect.max),
        CornerRadius::ZERO,
        scrim,
    );
    painter.rect_filled(
        Rect::from_min_max(
            Pos2::new(img_rect.left(), crop_rect.top()),
            Pos2::new(crop_rect.left(), crop_rect.bottom()),
        ),
        CornerRadius::ZERO,
        scrim,
    );
    painter.rect_filled(
        Rect::from_min_max(
            Pos2::new(crop_rect.right(), crop_rect.top()),
            Pos2::new(img_rect.right(), crop_rect.bottom()),
        ),
        CornerRadius::ZERO,
        scrim,
    );

    // Rule-of-thirds guides
    let guide = Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 85));
    for i in 1..=2 {
        let tx = crop_rect.left() + crop_rect.width() * (i as f32 / 3.0);
        let ty = crop_rect.top() + crop_rect.height() * (i as f32 / 3.0);
        painter.line_segment(
            [
                Pos2::new(tx, crop_rect.top()),
                Pos2::new(tx, crop_rect.bottom()),
            ],
            guide,
        );
        painter.line_segment(
            [
                Pos2::new(crop_rect.left(), ty),
                Pos2::new(crop_rect.right(), ty),
            ],
            guide,
        );
    }

    // Crop outline
    painter.rect_stroke(
        crop_rect,
        CornerRadius::ZERO,
        Stroke::new(1.5_f32, tokens.accent),
        egui::StrokeKind::Middle,
    );

    // Interactive corner handles
    let corners = [
        ("tl", crop_rect.left_top(), -1.0, -1.0),
        ("tr", crop_rect.right_top(), 1.0, -1.0),
        ("bl", crop_rect.left_bottom(), -1.0, 1.0),
        ("br", crop_rect.right_bottom(), 1.0, 1.0),
    ];

    let mut changed = false;
    for (name, pos, sx, sy) in corners {
        let hrect = Rect::from_center_size(pos, Vec2::splat(16.0));
        let hresp = ui.interact(hrect, ui.id().with(("crop_handle", name)), Sense::drag());
        painter.circle_filled(pos, 5.5, tokens.accent);
        painter.circle_stroke(pos, 5.5, Stroke::new(1.5_f32, Color32::WHITE));
        if hresp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        }
        if hresp.dragged() {
            let d = hresp.drag_delta();
            let dx = d.x / img_rect.width().max(1.0);
            let dy = d.y / img_rect.height().max(1.0);
            let mut next = *crop;
            if sx < 0.0 {
                next.x += dx;
                next.width -= dx;
            } else {
                next.width += dx;
            }
            if sy < 0.0 {
                next.y += dy;
                next.height -= dy;
            } else {
                next.height += dy;
            }
            if let Some(target_ratio) = aspect {
                let img_ratio = img_rect.width() / img_rect.height().max(1.0);
                let desired_norm_h = (next.width * img_ratio) / target_ratio;
                next.height = desired_norm_h.clamp(0.05, 1.0 - next.y);
            }
            *crop = next.clamped();
            changed = true;
        }
    }

    // Center drag moves the entire crop window
    let body_resp = ui.interact(
        crop_rect.shrink(10.0),
        ui.id().with("crop_body"),
        Sense::drag(),
    );
    if body_resp.dragged() {
        let d = body_resp.drag_delta();
        crop.x = (crop.x + d.x / img_rect.width().max(1.0)).clamp(0.0, 1.0 - crop.width);
        crop.y = (crop.y + d.y / img_rect.height().max(1.0)).clamp(0.0, 1.0 - crop.height);
        changed = true;
    }

    if changed {
        cmds.push(AppCommand::EditsChanged);
    }
}

fn show_empty_state(
    ui: &mut egui::Ui,
    recent_files: &[PathBuf],
    tokens: &ThemeTokens,
    cmds: &mut Vec<AppCommand>,
) {
    ui.vertical_centered(|ui| {
        let avail_h = ui.available_height();
        ui.add_space((avail_h * 0.24).max(32.0));

        let (logo_rect, _) = ui.allocate_exact_size(Vec2::splat(68.0), Sense::hover());
        paint_brand_logo(ui.painter(), logo_rect, tokens);

        ui.add_space(16.0);
        ui.label(
            RichText::new("Fovea")
                .size(26.0)
                .strong()
                .color(tokens.text_primary),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new("Fast, lightweight image viewing — drag an image here or open a file.")
                .size(13.0)
                .color(tokens.text_secondary),
        );

        ui.add_space(22.0);
        ui.horizontal(|ui| {
            let group_w = 246.0;
            ui.add_space(((ui.available_width() - group_w) * 0.5).max(0.0));
            let open_btn =
                egui::Button::new(RichText::new("Open Image").color(Color32::WHITE).strong())
                    .fill(tokens.accent)
                    .stroke(Stroke::NONE)
                    .min_size(Vec2::new(118.0, 34.0));
            if ui.add(open_btn).clicked() {
                cmds.push(AppCommand::OpenFileDialog);
            }
            ui.add_space(6.0);
            let folder_btn =
                egui::Button::new(RichText::new("Open Folder").color(tokens.text_primary))
                    .fill(tokens.surface_hover)
                    .stroke(Stroke::new(1.0_f32, tokens.border_strong))
                    .min_size(Vec2::new(118.0, 34.0));
            if ui.add(folder_btn).clicked() {
                cmds.push(AppCommand::OpenFolderDialog);
            }
        });

        ui.add_space(14.0);
        ui.label(
            RichText::new("JPEG · PNG · WebP · GIF · SVG · TIFF · BMP · ICO · QOI · TGA · HDR")
                .monospace()
                .size(10.5)
                .color(tokens.text_muted),
        );

        if !recent_files.is_empty() {
            ui.add_space(28.0);
            ui.label(
                RichText::new("RECENT FILES")
                    .size(10.0)
                    .strong()
                    .color(tokens.text_muted),
            );
            ui.add_space(6.0);

            for path in recent_files.iter().take(5) {
                let name = path
                    .file_name()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| path.to_string_lossy().to_string());
                let btn =
                    egui::Button::new(RichText::new(name).size(12.0).color(tokens.text_secondary))
                        .frame(false);
                if ui
                    .add(btn)
                    .on_hover_text(path.to_string_lossy().to_string())
                    .clicked()
                {
                    cmds.push(AppCommand::OpenPath(path.clone()));
                }
            }
        }
    });
}

fn show_error_state(
    ui: &mut egui::Ui,
    error: &str,
    current_path: Option<&PathBuf>,
    tokens: &ThemeTokens,
    cmds: &mut Vec<AppCommand>,
) {
    ui.vertical_centered(|ui| {
        let avail_h = ui.available_height();
        ui.add_space((avail_h * 0.30).max(40.0));

        ui.label(
            RichText::new("Unable to display image")
                .size(17.0)
                .strong()
                .color(tokens.danger),
        );
        ui.add_space(8.0);
        ui.add(
            egui::Label::new(RichText::new(error).size(12.5).color(tokens.text_secondary)).wrap(),
        );
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            let group_w = 240.0;
            ui.add_space(((ui.available_width() - group_w) * 0.5).max(0.0));
            if ui.button("Previous").clicked() {
                cmds.push(AppCommand::PrevImage);
            }
            if ui.button("Next").clicked() {
                cmds.push(AppCommand::NextImage);
            }
            if current_path.is_some() && ui.button("Reveal").clicked() {
                cmds.push(AppCommand::RevealInExplorer);
            }
        });
    });
}
