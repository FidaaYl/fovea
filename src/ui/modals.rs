use eframe::egui::{
    self, Align2, Color32, CornerRadius, Frame, Margin, RichText, ScrollArea, Slider, Stroke, Vec2,
};

use crate::config::{KeyBinding, Settings, ShortcutAction};
use crate::models::{CanvasBackground, ThemeMode};
use crate::ui::AppCommand;
use crate::ui::icons::paint_brand_logo;
use crate::ui::theme::ThemeTokens;

#[derive(Debug, Default)]
pub struct ModalState {
    pub rename_open: bool,
    pub rename_input: String,
    pub rename_error: Option<String>,
    pub delete_open: bool,
    pub settings_open: bool,
    pub settings_tab: SettingsTab,
    pub capturing_shortcut: Option<ShortcutAction>,
    pub about_open: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsTab {
    #[default]
    General,
    Appearance,
    Shortcuts,
}

/// Outcomes produced by modal dialogs during the current frame.
#[derive(Debug, Default)]
pub struct ModalOutcome {
    pub confirm_rename: Option<String>,
    pub confirm_delete: bool,
    pub settings_dirty: bool,
}

/// Draw any active modal dialogs cleanly centered with subtle scrims.
pub fn show_modals(
    ctx: &egui::Context,
    modals: &mut ModalState,
    settings: &mut Settings,
    current_file_name: Option<&str>,
    tokens: &ThemeTokens,
    cmds: &mut Vec<AppCommand>,
) -> ModalOutcome {
    let mut outcome = ModalOutcome::default();
    let confirm_rename = &mut outcome.confirm_rename;
    let confirm_delete = &mut outcome.confirm_delete;
    let settings_dirty = &mut outcome.settings_dirty;
    // Rename Dialog
    if modals.rename_open {
        let mut open = modals.rename_open;
        egui::Window::new("Rename Image")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(360.0, 120.0))
            .show(ctx, |ui| {
                ui.label(
                    RichText::new("Enter a new filename (including extension):")
                        .size(12.0)
                        .color(tokens.text_secondary),
                );
                ui.add_space(6.0);
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut modals.rename_input)
                        .desired_width(ui.available_width()),
                );
                resp.request_focus();
                if let Some(ref err) = modals.rename_error {
                    ui.add_space(4.0);
                    ui.label(RichText::new(err).size(11.5).color(tokens.danger));
                }
                ui.add_space(12.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let submit = ui
                        .add(
                            egui::Button::new(RichText::new("Rename").color(Color32::WHITE))
                                .fill(tokens.accent)
                                .stroke(Stroke::NONE),
                        )
                        .clicked()
                        || ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if submit {
                        *confirm_rename = Some(modals.rename_input.clone());
                    }
                    if ui.button("Cancel").clicked()
                        || ui.input(|i| i.key_pressed(egui::Key::Escape))
                    {
                        modals.rename_open = false;
                        modals.rename_error = None;
                    }
                });
            });
        if !open {
            modals.rename_open = false;
            modals.rename_error = None;
        }
    }

    // Delete Confirmation Dialog
    if modals.delete_open {
        let mut open = modals.delete_open;
        egui::Window::new("Delete Image")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(380.0, 140.0))
            .show(ctx, |ui| {
                let name = current_file_name.unwrap_or("this image");
                let action_text = if settings.use_recycle_bin {
                    "Move to Recycle Bin?"
                } else {
                    "Permanently delete this file? This cannot be undone."
                };
                ui.label(RichText::new(action_text).size(13.0).strong());
                ui.add_space(4.0);
                ui.label(
                    RichText::new(name)
                        .monospace()
                        .size(11.5)
                        .color(tokens.text_secondary),
                );
                ui.add_space(8.0);
                if ui
                    .checkbox(&mut settings.use_recycle_bin, "Send to Recycle Bin (safer)")
                    .changed()
                {
                    *settings_dirty = true;
                }
                ui.add_space(10.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let confirm_btn = egui::Button::new(
                        RichText::new(if settings.use_recycle_bin {
                            "Move to Bin"
                        } else {
                            "Delete Permanently"
                        })
                        .color(Color32::WHITE),
                    )
                    .fill(tokens.danger)
                    .stroke(Stroke::NONE);
                    if ui.add(confirm_btn).clicked() {
                        *confirm_delete = true;
                        modals.delete_open = false;
                    }
                    if ui.button("Cancel").clicked()
                        || ui.input(|i| i.key_pressed(egui::Key::Escape))
                    {
                        modals.delete_open = false;
                    }
                });
            });
        if !open {
            modals.delete_open = false;
        }
    }

    // Settings & Keyboard Shortcuts Dialog
    if modals.settings_open {
        let mut open = modals.settings_open;
        egui::Window::new("Settings & Shortcuts")
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .default_size(Vec2::new(560.0, 440.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    for (tab, label) in [
                        (SettingsTab::General, "General"),
                        (SettingsTab::Appearance, "Appearance"),
                        (SettingsTab::Shortcuts, "Keyboard Shortcuts"),
                    ] {
                        let active = modals.settings_tab == tab;
                        if ui
                            .selectable_label(
                                active,
                                RichText::new(label).color(if active {
                                    tokens.accent
                                } else {
                                    tokens.text_secondary
                                }),
                            )
                            .clicked()
                        {
                            modals.settings_tab = tab;
                            modals.capturing_shortcut = None;
                        }
                    }
                });
                ui.separator();
                ui.add_space(6.0);

                match modals.settings_tab {
                    SettingsTab::General => {
                        if ui
                            .checkbox(
                                &mut settings.wheel_navigates,
                                "Mouse wheel navigates images (Ctrl+Wheel to zoom)",
                            )
                            .changed()
                        {
                            *settings_dirty = true;
                        }
                        if ui
                            .checkbox(
                                &mut settings.confirm_delete,
                                "Confirm before deleting images",
                            )
                            .changed()
                        {
                            *settings_dirty = true;
                        }
                        if ui
                            .checkbox(
                                &mut settings.use_recycle_bin,
                                "Move deleted images to OS Recycle Bin",
                            )
                            .changed()
                        {
                            *settings_dirty = true;
                        }
                        if ui
                            .checkbox(
                                &mut settings.slideshow_loop,
                                "Loop slideshow at end of folder",
                            )
                            .changed()
                        {
                            *settings_dirty = true;
                        }
                        if ui
                            .checkbox(&mut settings.slideshow_shuffle, "Shuffle slideshow order")
                            .changed()
                        {
                            *settings_dirty = true;
                        }
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.label("Slideshow interval:");
                            if ui
                                .add(
                                    Slider::new(&mut settings.slideshow_interval_secs, 0.5..=30.0)
                                        .suffix(" s"),
                                )
                                .changed()
                            {
                                *settings_dirty = true;
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("Image cache budget:");
                            if ui
                                .add(
                                    Slider::new(&mut settings.memory_cache_mb, 64..=1024)
                                        .suffix(" MB"),
                                )
                                .changed()
                            {
                                *settings_dirty = true;
                            }
                        });
                    }
                    SettingsTab::Appearance => {
                        ui.label(RichText::new("Theme").strong().size(12.0));
                        ui.horizontal(|ui| {
                            for mode in ThemeMode::all() {
                                if ui
                                    .selectable_label(settings.theme == *mode, mode.label())
                                    .clicked()
                                {
                                    cmds.push(AppCommand::SetTheme(*mode));
                                }
                            }
                        });
                        ui.add_space(10.0);
                        ui.label(RichText::new("Canvas Background").strong().size(12.0));
                        ui.horizontal_wrapped(|ui| {
                            for bg in CanvasBackground::all() {
                                if ui
                                    .selectable_label(settings.canvas_background == *bg, bg.label())
                                    .clicked()
                                {
                                    cmds.push(AppCommand::SetCanvasBackground(*bg));
                                }
                            }
                        });
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.label("Thumbnail size:");
                            if ui
                                .add(
                                    Slider::new(&mut settings.thumbnail_size, 52.0..=150.0)
                                        .suffix(" px"),
                                )
                                .changed()
                            {
                                *settings_dirty = true;
                            }
                        });
                        if ui
                            .checkbox(
                                &mut settings.smooth_transitions,
                                "Smooth fade transition between images",
                            )
                            .changed()
                        {
                            *settings_dirty = true;
                        }
                        if ui
                            .checkbox(&mut settings.show_statusbar, "Show status bar")
                            .changed()
                        {
                            *settings_dirty = true;
                        }
                    }
                    SettingsTab::Shortcuts => {
                        // Listen for key press if capturing a binding
                        if let Some(target_action) = modals.capturing_shortcut {
                            ui.label(
                                RichText::new(format!(
                                    "Press a key combination for '{}' (Esc to cancel)…",
                                    target_action.label()
                                ))
                                .color(tokens.accent)
                                .size(12.0),
                            );
                            ui.input(|i| {
                                if i.key_pressed(egui::Key::Escape) {
                                    modals.capturing_shortcut = None;
                                    return;
                                }
                                for event in &i.events {
                                    if let egui::Event::Key {
                                        key,
                                        pressed: true,
                                        repeat: false,
                                        modifiers,
                                        ..
                                    } = *event
                                        && let Some(binding) =
                                            KeyBinding::from_egui_key(key, modifiers)
                                    {
                                        settings.shortcuts.set(target_action, binding);
                                        modals.capturing_shortcut = None;
                                        *settings_dirty = true;
                                        break;
                                    }
                                }
                            });
                            ui.add_space(6.0);
                        }

                        ScrollArea::vertical().max_height(310.0).show(ui, |ui| {
                            for action in ShortcutAction::all() {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(action.label())
                                            .size(12.0)
                                            .color(tokens.text_primary),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            let is_capturing =
                                                modals.capturing_shortcut == Some(*action);
                                            let label = if is_capturing {
                                                "Press key…".to_string()
                                            } else {
                                                settings.shortcuts.hint(*action)
                                            };
                                            if ui
                                                .add(
                                                    egui::Button::new(
                                                        RichText::new(label)
                                                            .monospace()
                                                            .size(11.0)
                                                            .color(if is_capturing {
                                                                tokens.accent
                                                            } else {
                                                                tokens.text_secondary
                                                            }),
                                                    )
                                                    .min_size(Vec2::new(92.0, 22.0)),
                                                )
                                                .clicked()
                                            {
                                                modals.capturing_shortcut = Some(*action);
                                            }
                                            ui.label(
                                                RichText::new(action.category())
                                                    .size(10.0)
                                                    .color(tokens.text_muted),
                                            );
                                        },
                                    );
                                });
                            }
                        });
                        ui.add_space(6.0);
                        if ui.button("Reset Shortcuts to Defaults").clicked() {
                            settings.shortcuts.reset();
                            *settings_dirty = true;
                        }
                    }
                }
            });
        if !open {
            modals.settings_open = false;
            modals.capturing_shortcut = None;
        }
    }

    // About Modal
    if modals.about_open {
        let mut open = modals.about_open;
        egui::Window::new("About Fovea")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(340.0, 220.0))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(8.0);
                    let (logo, _) =
                        ui.allocate_exact_size(Vec2::splat(52.0), egui::Sense::hover());
                    paint_brand_logo(ui.painter(), logo, tokens);
                    ui.add_space(10.0);
                    ui.label(RichText::new("Fovea").size(20.0).strong());
                    ui.label(
                        RichText::new(format!("Version {}", env!("CARGO_PKG_VERSION")))
                            .monospace()
                            .size(11.5)
                            .color(tokens.accent),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(
                            "A fast, lightweight, precision desktop image viewer written in pure Rust with egui & eframe.",
                        )
                        .size(12.0)
                        .color(tokens.text_secondary),
                    );
                    ui.add_space(10.0);
                    Frame::new()
                        .fill(tokens.input_bg)
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new("Press F1 for shortcuts · MIT License")
                                    .size(11.0)
                                    .color(tokens.text_muted),
                            );
                        });
                });
            });
        if !open {
            modals.about_open = false;
        }
    }

    outcome
}
