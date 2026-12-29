use eframe::egui::{self, Color32, Frame, Margin, RichText, ScrollArea, Slider, Stroke};

use crate::core::formats::ExportFormat;
use crate::models::EditAdjustments;
use crate::ui::AppCommand;
use crate::ui::icons::{Icon, icon_button_sized};
use crate::ui::theme::ThemeTokens;

/// Collapsible right-side non-destructive editing and export panel.
pub fn show_editor_panel(
    ctx: &egui::Context,
    adjustments: &mut EditAdjustments,
    crop_mode: bool,
    export_format: &mut ExportFormat,
    jpeg_quality: &mut u8,
    tokens: &ThemeTokens,
    cmds: &mut Vec<AppCommand>,
) {
    let frame = Frame::new()
        .fill(tokens.panel_bg)
        .stroke(Stroke::new(0.0_f32, Color32::TRANSPARENT))
        .inner_margin(Margin::symmetric(14, 12));

    egui::SidePanel::right("fovea_editor_panel")
        .exact_width(276.0)
        .resizable(false)
        .frame(frame)
        .show_separator_line(false)
        .show(ctx, |ui| {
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
                    RichText::new("Adjust & Export")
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
                        "Close Edit Panel (E)",
                        tokens,
                    )
                    .clicked()
                    {
                        cmds.push(AppCommand::ToggleEditor);
                    }
                });
            });
            ui.add_space(4.0);
            ui.add(
                egui::Label::new(
                    RichText::new("Non-destructive — originals are never overwritten.")
                        .size(10.5)
                        .color(tokens.text_muted),
                )
                .wrap(),
            );
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(8.0);

            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // Transform
                    ui.label(
                        RichText::new("TRANSFORM")
                            .size(10.0)
                            .strong()
                            .color(tokens.text_muted),
                    );
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if ui
                            .button("↺ Left")
                            .on_hover_text("Rotate 90° CCW")
                            .clicked()
                        {
                            cmds.push(AppCommand::RotateCcw);
                        }
                        if ui
                            .button("↻ Right")
                            .on_hover_text("Rotate 90° CW")
                            .clicked()
                        {
                            cmds.push(AppCommand::RotateCw);
                        }
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        let fh = ui
                            .selectable_label(adjustments.flip_horizontal, "Flip H")
                            .on_hover_text("Flip Horizontally");
                        if fh.clicked() {
                            cmds.push(AppCommand::FlipHorizontal);
                        }
                        let fv = ui
                            .selectable_label(adjustments.flip_vertical, "Flip V")
                            .on_hover_text("Flip Vertically");
                        if fv.clicked() {
                            cmds.push(AppCommand::FlipVertical);
                        }
                    });

                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("CROP")
                            .size(10.0)
                            .strong()
                            .color(tokens.text_muted),
                    );
                    ui.add_space(2.0);
                    ui.horizontal(|ui| {
                        let label = if crop_mode {
                            "Done Cropping"
                        } else {
                            "Toggle Crop Box"
                        };
                        if ui.selectable_label(crop_mode, label).clicked() {
                            cmds.push(AppCommand::ToggleCropMode);
                        }
                        if adjustments.crop.is_some() && ui.button("Clear").clicked() {
                            cmds.push(AppCommand::ApplyCropReset);
                        }
                    });
                    if crop_mode {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new("Drag corners on the image to adjust.")
                                .size(10.5)
                                .color(tokens.text_muted),
                        );
                        ui.horizontal_wrapped(|ui| {
                            for (name, ratio) in [
                                ("Free", None),
                                ("1:1", Some(1.0)),
                                ("4:3", Some(4.0 / 3.0)),
                                ("3:2", Some(3.0 / 2.0)),
                                ("16:9", Some(16.0 / 9.0)),
                            ] {
                                if ui.small_button(name).clicked() {
                                    cmds.push(AppCommand::SetCropAspect(ratio));
                                }
                            }
                        });
                    }

                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("COLOR")
                            .size(10.0)
                            .strong()
                            .color(tokens.text_muted),
                    );
                    ui.add_space(3.0);

                    let mut changed = false;
                    changed |= adj_slider(ui, "Brightness", &mut adjustments.brightness, tokens);
                    changed |= adj_slider(ui, "Contrast", &mut adjustments.contrast, tokens);
                    changed |= adj_slider(ui, "Saturation", &mut adjustments.saturation, tokens);
                    if changed {
                        cmds.push(AppCommand::EditsChanged);
                    }

                    ui.add_space(4.0);
                    let is_dirty = !adjustments.is_identity();
                    if ui
                        .add_enabled(is_dirty, egui::Button::new("Reset All Adjustments"))
                        .clicked()
                    {
                        cmds.push(AppCommand::ResetEdits);
                    }

                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(6.0);

                    ui.label(
                        RichText::new("EXPORT / SAVE AS")
                            .size(10.0)
                            .strong()
                            .color(tokens.text_muted),
                    );
                    ui.add_space(6.0);

                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Format")
                                .size(12.0)
                                .color(tokens.text_secondary),
                        );
                        egui::ComboBox::from_id_salt("export_format_combo")
                            .selected_text(export_format.label())
                            .width(120.0)
                            .show_ui(ui, |ui| {
                                for fmt in ExportFormat::all() {
                                    ui.selectable_value(export_format, *fmt, fmt.label());
                                }
                            });
                    });

                    if *export_format == ExportFormat::Jpeg {
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Quality")
                                    .size(12.0)
                                    .color(tokens.text_secondary),
                            );
                            ui.add(Slider::new(jpeg_quality, 40..=100).suffix("%"));
                        });
                    }

                    ui.add_space(10.0);
                    let save_btn =
                        egui::Button::new(RichText::new("Save As…").color(Color32::WHITE).strong())
                            .fill(tokens.accent)
                            .stroke(Stroke::NONE)
                            .corner_radius(egui::CornerRadius::same(5))
                            .min_size(egui::vec2(ui.available_width(), 32.0));
                    if ui.add(save_btn).clicked() {
                        cmds.push(AppCommand::ExportImage(*export_format, *jpeg_quality));
                    }
                    ui.add_space(8.0);
                });
        });
}

fn adj_slider(ui: &mut egui::Ui, label: &str, value: &mut f32, tokens: &ThemeTokens) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        let lbl = ui.add(
            egui::Label::new(RichText::new(label).size(12.0).color(tokens.text_secondary))
                .sense(egui::Sense::click()),
        );
        if lbl.on_hover_text("Double-click to reset").double_clicked() {
            *value = 0.0;
            changed = true;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!("{:+}", (*value * 100.0).round() as i32))
                    .monospace()
                    .size(11.0)
                    .color(if value.abs() > 0.005 {
                        tokens.accent
                    } else {
                        tokens.text_muted
                    }),
            );
        });
    });
    ui.spacing_mut().slider_width = (ui.available_width() - 8.0).max(120.0);
    let resp = ui.add(
        Slider::new(value, -1.0..=1.0)
            .show_value(false)
            .step_by(0.01),
    );
    if resp.changed() {
        changed = true;
    }
    ui.add_space(1.0);
    changed
}
