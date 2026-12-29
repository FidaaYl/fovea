use eframe::egui::{self, Color32, Frame, Margin, RichText, ScrollArea, Stroke};

use crate::core::formats::format_file_size;
use crate::core::metadata::format_system_time;
use crate::models::ImageMetadata;
use crate::ui::AppCommand;
use crate::ui::icons::{Icon, icon_button_sized};
use crate::ui::theme::ThemeTokens;

/// Collapsible right-side Information & EXIF inspector panel.
pub fn show_inspector(
    ctx: &egui::Context,
    metadata: Option<&ImageMetadata>,
    is_favorite: bool,
    tokens: &ThemeTokens,
    cmds: &mut Vec<AppCommand>,
) {
    let frame = Frame::new()
        .fill(tokens.panel_bg)
        .stroke(Stroke::new(0.0_f32, Color32::TRANSPARENT))
        .inner_margin(Margin::symmetric(14, 12));

    egui::SidePanel::right("fovea_inspector")
        .exact_width(276.0)
        .resizable(false)
        .frame(frame)
        .show_separator_line(false)
        .show(ctx, |ui| {
            // Left hairline border
            let rect = ui.max_rect();
            ui.painter().line_segment(
                [
                    egui::pos2(rect.left() - 14.0, rect.top() - 12.0),
                    egui::pos2(rect.left() - 14.0, rect.bottom() + 12.0),
                ],
                Stroke::new(1.0_f32, tokens.border),
            );

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Image Info")
                        .size(13.5)
                        .strong()
                        .color(tokens.text_primary),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if icon_button_sized(
                        ui,
                        Icon::Close,
                        false,
                        true,
                        22.0,
                        "Close Info Panel (I)",
                        tokens,
                    )
                    .clicked()
                    {
                        cmds.push(AppCommand::ToggleInspector);
                    }
                });
            });
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(8.0);

            let Some(meta) = metadata else {
                ui.label(
                    RichText::new("No image selected.")
                        .color(tokens.text_muted)
                        .size(12.0),
                );
                return;
            };

            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // Quick actions bar
                    ui.horizontal(|ui| {
                        let fav_label = if is_favorite { "Favorited" } else { "Favorite" };
                        if ui
                            .button(RichText::new(fav_label).size(11.5).color(if is_favorite {
                                tokens.accent
                            } else {
                                tokens.text_primary
                            }))
                            .clicked()
                        {
                            cmds.push(AppCommand::ToggleFavorite);
                        }
                        if ui.button(RichText::new("Copy Path").size(11.5)).clicked() {
                            cmds.push(AppCommand::CopyPath);
                        }
                        if ui.button(RichText::new("Reveal").size(11.5)).clicked() {
                            cmds.push(AppCommand::RevealInExplorer);
                        }
                    });

                    ui.add_space(6.0);
                    section_heading(ui, "FILE", tokens);
                    egui::Grid::new("insp_file_grid")
                        .num_columns(2)
                        .spacing([10.0, 2.0])
                        .min_col_width(76.0)
                        .show(ui, |ui| {
                            info_row(ui, "Name", &meta.file_name, tokens);
                            info_row(
                                ui,
                                "Extension",
                                &if meta.extension.is_empty() {
                                    "—".to_string()
                                } else {
                                    meta.extension.to_ascii_uppercase()
                                },
                                tokens,
                            );
                            info_row(ui, "Format", &meta.format_name, tokens);
                            info_row(ui, "File Size", &format_file_size(meta.file_size), tokens);
                            info_row(ui, "Modified", &format_system_time(meta.modified), tokens);
                        });

                    ui.add_space(8.0);
                    section_heading(ui, "DIMENSIONS", tokens);
                    egui::Grid::new("insp_dim_grid")
                        .num_columns(2)
                        .spacing([10.0, 2.0])
                        .min_col_width(76.0)
                        .show(ui, |ui| {
                            info_row(
                                ui,
                                "Resolution",
                                &format!("{} × {} px", meta.original_width, meta.original_height),
                                tokens,
                            );
                            if meta.is_downsampled {
                                info_row(
                                    ui,
                                    "GPU Preview",
                                    &format!("{} × {} px", meta.width, meta.height),
                                    tokens,
                                );
                            }
                            info_row(
                                ui,
                                "Megapixels",
                                &format!("{:.2} MP", meta.megapixels()),
                                tokens,
                            );
                            info_row(ui, "Aspect Ratio", &meta.aspect_ratio_label(), tokens);
                            if let Some(ref depth) = meta.color_depth {
                                info_row(ui, "Color Depth", depth, tokens);
                            }
                            info_row(
                                ui,
                                "Transparency",
                                if meta.has_alpha {
                                    "Yes (Alpha)"
                                } else {
                                    "Opaque"
                                },
                                tokens,
                            );
                            if meta.is_animated {
                                info_row(
                                    ui,
                                    "Animation",
                                    &format!("{} frames", meta.frame_count),
                                    tokens,
                                );
                            }
                            info_row(
                                ui,
                                "Decode Time",
                                &format!("{:.1} ms", meta.decode_time_ms),
                                tokens,
                            );
                        });

                    ui.add_space(8.0);
                    section_heading(ui, "CAMERA & EXIF", tokens);
                    if meta.exif.is_empty() {
                        ui.label(
                            RichText::new("No EXIF metadata embedded.")
                                .size(11.5)
                                .color(tokens.text_muted),
                        );
                    } else {
                        egui::Grid::new("insp_exif_grid")
                            .num_columns(2)
                            .spacing([10.0, 2.0])
                            .min_col_width(76.0)
                            .show(ui, |ui| {
                                if let Some(ref v) = meta.exif.camera_make {
                                    info_row(ui, "Make", v, tokens);
                                }
                                if let Some(ref v) = meta.exif.camera_model {
                                    info_row(ui, "Camera", v, tokens);
                                }
                                if let Some(ref v) = meta.exif.lens_model {
                                    info_row(ui, "Lens", v, tokens);
                                }
                                if let Some(ref v) = meta.exif.date_taken {
                                    info_row(ui, "Date Taken", v, tokens);
                                }
                                if let Some(ref v) = meta.exif.focal_length {
                                    info_row(ui, "Focal Length", v, tokens);
                                }
                                if let Some(ref v) = meta.exif.aperture {
                                    info_row(ui, "Aperture", v, tokens);
                                }
                                if let Some(ref v) = meta.exif.shutter_speed {
                                    info_row(ui, "Shutter", v, tokens);
                                }
                                if let Some(ref v) = meta.exif.iso {
                                    info_row(ui, "ISO", v, tokens);
                                }
                                if let Some(ref v) = meta.exif.exposure_bias {
                                    info_row(ui, "Exp. Bias", v, tokens);
                                }
                                if let Some(ref v) = meta.exif.white_balance {
                                    info_row(ui, "White Bal.", v, tokens);
                                }
                                if let Some(ref v) = meta.exif.flash {
                                    info_row(ui, "Flash", v, tokens);
                                }
                                if let Some(ref v) = meta.exif.color_space {
                                    info_row(ui, "Color Space", v, tokens);
                                }
                                if let Some(ref v) = meta.exif.software {
                                    info_row(ui, "Software", v, tokens);
                                }
                                if let Some(ref v) = meta.exif.gps_coordinates {
                                    info_row(ui, "GPS", v, tokens);
                                }
                            });
                    }

                    ui.add_space(14.0);
                    section_heading(ui, "LOCATION", tokens);
                    ui.add(
                        egui::Label::new(
                            RichText::new(meta.path.to_string_lossy().to_string())
                                .monospace()
                                .size(10.5)
                                .color(tokens.text_secondary),
                        )
                        .wrap(),
                    );
                });
        });
}

fn section_heading(ui: &mut egui::Ui, label: &str, tokens: &ThemeTokens) {
    ui.label(
        RichText::new(label)
            .size(10.0)
            .strong()
            .color(tokens.text_muted),
    );
    ui.add_space(2.0);
}

fn info_row(ui: &mut egui::Ui, key: &str, value: &str, tokens: &ThemeTokens) {
    ui.label(RichText::new(key).size(11.0).color(tokens.text_muted));
    ui.add_sized(
        [150.0, 14.0],
        egui::Label::new(RichText::new(value).size(11.0).color(tokens.text_primary)).truncate(),
    )
    .on_hover_text(value);
    ui.end_row();
}
