use std::path::Path;

use eframe::egui::{self, Align, Color32, Frame, Layout, Margin, RichText, Stroke};

use crate::core::formats::format_file_size;
use crate::models::{ImageMetadata, ZoomMode};
use crate::ui::theme::ThemeTokens;

pub struct StatusBarView<'a> {
    pub metadata: Option<&'a ImageMetadata>,
    pub current_index: Option<usize>,
    pub total_images: usize,
    pub zoom_mode: ZoomMode,
    pub zoom_factor: f32,
    pub active_directory: Option<&'a Path>,
    pub is_loading: bool,
    pub is_slideshow: bool,
    pub anim_frame: usize,
    pub anim_total: usize,
    pub cache_mb: f32,
}

pub fn show_statusbar(ctx: &egui::Context, view: &StatusBarView<'_>, tokens: &ThemeTokens) {
    let frame = Frame::new()
        .fill(tokens.chrome_bg)
        .stroke(Stroke::new(0.0_f32, Color32::TRANSPARENT))
        .inner_margin(Margin::symmetric(12, 3));

    egui::TopBottomPanel::bottom("fovea_statusbar")
        .exact_height(24.0)
        .frame(frame)
        .show_separator_line(false)
        .show(ctx, |ui| {
            let rect = ui.max_rect();
            ui.painter().line_segment(
                [
                    egui::pos2(rect.left() - 12.0, rect.top() - 3.0),
                    egui::pos2(rect.right() + 12.0, rect.top() - 3.0),
                ],
                Stroke::new(1.0_f32, tokens.border),
            );

            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;

                if view.total_images > 0 {
                    let idx_label = match view.current_index {
                        Some(i) => format!("{} / {}", i + 1, view.total_images),
                        None => format!("{} items", view.total_images),
                    };
                    ui.label(
                        RichText::new(idx_label)
                            .monospace()
                            .size(11.0)
                            .color(tokens.text_secondary),
                    );
                }

                if let Some(meta) = view.metadata {
                    let dims = format!("{} × {}", meta.original_width, meta.original_height);
                    ui.label(
                        RichText::new(dims)
                            .monospace()
                            .size(11.0)
                            .color(tokens.text_secondary),
                    );

                    ui.label(
                        RichText::new(meta.format_name.as_str())
                            .size(11.0)
                            .color(tokens.text_muted),
                    );

                    ui.label(
                        RichText::new(format_file_size(meta.file_size))
                            .monospace()
                            .size(11.0)
                            .color(tokens.text_muted),
                    );

                    let mode_tag = match view.zoom_mode {
                        ZoomMode::Fit => "Fit",
                        ZoomMode::Fill => "Fill",
                        ZoomMode::FitWidth => "Fit W",
                        ZoomMode::FitHeight => "Fit H",
                        ZoomMode::Actual => "1:1",
                        ZoomMode::Custom => "",
                    };
                    let ztxt = if mode_tag.is_empty() {
                        format!("{}%", (view.zoom_factor * 100.0).round() as i32)
                    } else {
                        format!(
                            "{} · {}%",
                            mode_tag,
                            (view.zoom_factor * 100.0).round() as i32
                        )
                    };
                    ui.label(
                        RichText::new(ztxt)
                            .monospace()
                            .size(11.0)
                            .color(tokens.text_secondary),
                    );

                    if view.anim_total > 1 {
                        ui.label(
                            RichText::new(format!(
                                "Frame {}/{}",
                                view.anim_frame + 1,
                                view.anim_total
                            ))
                            .monospace()
                            .size(11.0)
                            .color(tokens.accent),
                        );
                    }

                    if meta.is_downsampled {
                        ui.label(
                            RichText::new("Scaled Preview")
                                .size(11.0)
                                .color(tokens.warning),
                        );
                    }
                } else if view.is_loading {
                    ui.label(RichText::new("Decoding…").size(11.0).color(tokens.accent));
                } else {
                    ui.label(RichText::new("Ready").size(11.0).color(tokens.text_muted));
                }

                if view.is_slideshow {
                    ui.label(
                        RichText::new("SLIDESHOW")
                            .size(10.5)
                            .strong()
                            .color(tokens.accent),
                    );
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;

                    if view.cache_mb > 0.1 {
                        ui.label(
                            RichText::new(format!("Cache {:.0} MB", view.cache_mb))
                                .monospace()
                                .size(10.5)
                                .color(tokens.text_muted),
                        );
                    }

                    if let Some(meta) = view.metadata
                        && meta.decode_time_ms > 0.0
                    {
                        ui.label(
                            RichText::new(format!("{:.1} ms", meta.decode_time_ms))
                                .monospace()
                                .size(10.5)
                                .color(tokens.text_muted),
                        );
                    }

                    if let Some(dir) = view.active_directory {
                        let s = dir.to_string_lossy();
                        let display = if s.chars().count() > 52 {
                            let tail: String = s
                                .chars()
                                .rev()
                                .take(49)
                                .collect::<Vec<_>>()
                                .into_iter()
                                .rev()
                                .collect();
                            format!("…{}", tail)
                        } else {
                            s.to_string()
                        };
                        ui.label(RichText::new(display).size(11.0).color(tokens.text_muted))
                            .on_hover_text(s.to_string());
                    }
                });
            });
        });
}
