use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, Stroke, Vec2,
};

use crate::config::{ShortcutAction, ShortcutMap};
use crate::models::ImageMetadata;
use crate::ui::AppCommand;
use crate::ui::icons::{Icon, icon_button, paint_brand_logo};
use crate::ui::theme::{ThemeTokens, toolbar_divider};

pub struct ToolbarView<'a> {
    pub has_image: bool,
    pub total_images: usize,
    pub current_index: Option<usize>,
    pub file_name: Option<&'a str>,
    pub is_favorite: bool,
    pub is_slideshow: bool,
    pub zoom_percent: f32,
    pub show_filmstrip: bool,
    pub show_inspector: bool,
    pub show_editor: bool,
    pub is_fullscreen: bool,
    pub is_dark: bool,
    pub is_edited: bool,
    pub metadata: Option<&'a ImageMetadata>,
    pub shortcuts: &'a ShortcutMap,
}

pub fn show_toolbar(
    ctx: &egui::Context,
    view: &ToolbarView<'_>,
    tokens: &ThemeTokens,
    cmds: &mut Vec<AppCommand>,
) {
    let frame = Frame::new()
        .fill(tokens.chrome_bg)
        .stroke(Stroke::new(0.0_f32, Color32::TRANSPARENT))
        .inner_margin(Margin::symmetric(10, 6));

    egui::TopBottomPanel::top("fovea_toolbar")
        .exact_height(40.0)
        .frame(frame)
        .show_separator_line(false)
        .show(ctx, |ui| {
            // Paint crisp 1px bottom hairline border
            let panel_rect = ui.max_rect();
            ui.painter().line_segment(
                [
                    egui::pos2(panel_rect.left() - 10.0, panel_rect.bottom() + 6.0),
                    egui::pos2(panel_rect.right() + 10.0, panel_rect.bottom() + 6.0),
                ],
                Stroke::new(1.0_f32, tokens.border),
            );

            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;

                // Brand mark
                let (logo_rect, logo_resp) =
                    ui.allocate_exact_size(Vec2::splat(22.0), egui::Sense::click());
                paint_brand_logo(ui.painter(), logo_rect, tokens);
                if logo_resp.on_hover_text("About Fovea").clicked() {
                    cmds.push(AppCommand::OpenAbout);
                }
                ui.add_space(4.0);

                // File actions
                if icon_button(
                    ui,
                    Icon::OpenFile,
                    false,
                    true,
                    &format!(
                        "Open Image ({})",
                        view.shortcuts.hint(ShortcutAction::OpenFile)
                    ),
                    tokens,
                )
                .clicked()
                {
                    cmds.push(AppCommand::OpenFileDialog);
                }
                if icon_button(
                    ui,
                    Icon::OpenFolder,
                    false,
                    true,
                    &format!(
                        "Open Folder ({})",
                        view.shortcuts.hint(ShortcutAction::OpenFolder)
                    ),
                    tokens,
                )
                .clicked()
                {
                    cmds.push(AppCommand::OpenFolderDialog);
                }

                toolbar_divider(ui, tokens);

                // Navigation controls
                let can_nav = view.total_images > 1;
                if icon_button(
                    ui,
                    Icon::Prev,
                    false,
                    can_nav,
                    &format!(
                        "Previous ({})",
                        view.shortcuts.hint(ShortcutAction::PrevImage)
                    ),
                    tokens,
                )
                .clicked()
                {
                    cmds.push(AppCommand::PrevImage);
                }
                if icon_button(
                    ui,
                    Icon::Next,
                    false,
                    can_nav,
                    &format!("Next ({})", view.shortcuts.hint(ShortcutAction::NextImage)),
                    tokens,
                )
                .clicked()
                {
                    cmds.push(AppCommand::NextImage);
                }
                if icon_button(
                    ui,
                    if view.is_slideshow {
                        Icon::Pause
                    } else {
                        Icon::Play
                    },
                    view.is_slideshow,
                    view.total_images > 0,
                    &format!(
                        "{} Slideshow ({})",
                        if view.is_slideshow { "Pause" } else { "Start" },
                        view.shortcuts.hint(ShortcutAction::ToggleSlideshow)
                    ),
                    tokens,
                )
                .clicked()
                {
                    cmds.push(AppCommand::ToggleSlideshow);
                }

                if view.has_image {
                    toolbar_divider(ui, tokens);

                    // Favorite toggle
                    if icon_button(
                        ui,
                        if view.is_favorite {
                            Icon::StarFilled
                        } else {
                            Icon::Star
                        },
                        view.is_favorite,
                        true,
                        &format!(
                            "Favorite ({})",
                            view.shortcuts.hint(ShortcutAction::ToggleFavorite)
                        ),
                        tokens,
                    )
                    .clicked()
                    {
                        cmds.push(AppCommand::ToggleFavorite);
                    }

                    // Compact filename pill
                    if let Some(name) = view.file_name {
                        let max_chars = 30;
                        let truncated = truncate_middle(name, max_chars);
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(truncated)
                                .color(tokens.text_primary)
                                .size(12.5)
                                .strong(),
                        )
                        .on_hover_text(name);
                        if view.is_edited {
                            Frame::new()
                                .fill(tokens.accent_soft)
                                .corner_radius(CornerRadius::same(4))
                                .inner_margin(Margin::symmetric(5, 1))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new("EDITED")
                                            .size(9.5)
                                            .color(tokens.accent)
                                            .strong(),
                                    );
                                });
                        }
                    }
                }

                // Right-aligned toolbar controls
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;

                    if icon_button(
                        ui,
                        Icon::Settings,
                        false,
                        true,
                        "Settings & Shortcuts",
                        tokens,
                    )
                    .clicked()
                    {
                        cmds.push(AppCommand::OpenSettings);
                    }

                    if icon_button(
                        ui,
                        if view.is_fullscreen {
                            Icon::ExitFullscreen
                        } else {
                            Icon::Fullscreen
                        },
                        view.is_fullscreen,
                        true,
                        &format!(
                            "Fullscreen ({})",
                            view.shortcuts.hint(ShortcutAction::ToggleFullscreen)
                        ),
                        tokens,
                    )
                    .clicked()
                    {
                        cmds.push(AppCommand::ToggleFullscreen);
                    }

                    if icon_button(
                        ui,
                        if view.is_dark { Icon::Sun } else { Icon::Moon },
                        false,
                        true,
                        &format!(
                            "Toggle Theme ({})",
                            view.shortcuts.hint(ShortcutAction::ToggleTheme)
                        ),
                        tokens,
                    )
                    .clicked()
                    {
                        cmds.push(AppCommand::CycleTheme);
                    }

                    toolbar_divider(ui, tokens);

                    // Panel toggles
                    if icon_button(
                        ui,
                        Icon::Info,
                        view.show_inspector,
                        true,
                        &format!(
                            "Info & EXIF ({})",
                            view.shortcuts.hint(ShortcutAction::ToggleInspector)
                        ),
                        tokens,
                    )
                    .clicked()
                    {
                        cmds.push(AppCommand::ToggleInspector);
                    }
                    if icon_button(
                        ui,
                        Icon::Sliders,
                        view.show_editor,
                        view.has_image,
                        &format!(
                            "Edit & Export ({})",
                            view.shortcuts.hint(ShortcutAction::ToggleEditor)
                        ),
                        tokens,
                    )
                    .clicked()
                    {
                        cmds.push(AppCommand::ToggleEditor);
                    }
                    if icon_button(
                        ui,
                        Icon::Filmstrip,
                        view.show_filmstrip,
                        true,
                        &format!(
                            "Filmstrip ({})",
                            view.shortcuts.hint(ShortcutAction::ToggleFilmstrip)
                        ),
                        tokens,
                    )
                    .clicked()
                    {
                        cmds.push(AppCommand::ToggleFilmstrip);
                    }

                    toolbar_divider(ui, tokens);

                    // Quick rotate controls
                    if icon_button(
                        ui,
                        Icon::RotateCw,
                        false,
                        view.has_image,
                        &format!(
                            "Rotate Right ({})",
                            view.shortcuts.hint(ShortcutAction::RotateCw)
                        ),
                        tokens,
                    )
                    .clicked()
                    {
                        cmds.push(AppCommand::RotateCw);
                    }
                    if icon_button(
                        ui,
                        Icon::RotateCcw,
                        false,
                        view.has_image,
                        &format!(
                            "Rotate Left ({})",
                            view.shortcuts.hint(ShortcutAction::RotateCcw)
                        ),
                        tokens,
                    )
                    .clicked()
                    {
                        cmds.push(AppCommand::RotateCcw);
                    }

                    toolbar_divider(ui, tokens);

                    // Zoom controls
                    if icon_button(
                        ui,
                        Icon::Fill,
                        false,
                        view.has_image,
                        &format!(
                            "Fill Window ({})",
                            view.shortcuts.hint(ShortcutAction::ZoomFill)
                        ),
                        tokens,
                    )
                    .clicked()
                    {
                        cmds.push(AppCommand::ZoomFill);
                    }
                    if icon_button(
                        ui,
                        Icon::Fit,
                        false,
                        view.has_image,
                        &format!(
                            "Fit to Window ({})",
                            view.shortcuts.hint(ShortcutAction::ZoomFit)
                        ),
                        tokens,
                    )
                    .clicked()
                    {
                        cmds.push(AppCommand::ZoomFit);
                    }
                    if icon_button(
                        ui,
                        Icon::ZoomIn,
                        false,
                        view.has_image,
                        &format!("Zoom In ({})", view.shortcuts.hint(ShortcutAction::ZoomIn)),
                        tokens,
                    )
                    .clicked()
                    {
                        cmds.push(AppCommand::ZoomIn);
                    }

                    if view.has_image {
                        let zlabel = format!("{}%", (view.zoom_percent * 100.0).round() as i32);
                        let resp = ui.add(
                            egui::Button::new(
                                RichText::new(zlabel)
                                    .monospace()
                                    .size(11.5)
                                    .color(tokens.text_secondary),
                            )
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE)
                            .min_size(Vec2::new(46.0, 24.0)),
                        );
                        if resp.on_hover_text("Click to toggle 100% / Fit").clicked() {
                            if (view.zoom_percent - 1.0).abs() < 0.02 {
                                cmds.push(AppCommand::ZoomFit);
                            } else {
                                cmds.push(AppCommand::ZoomActual);
                            }
                        }
                    }

                    if icon_button(
                        ui,
                        Icon::ZoomOut,
                        false,
                        view.has_image,
                        &format!(
                            "Zoom Out ({})",
                            view.shortcuts.hint(ShortcutAction::ZoomOut)
                        ),
                        tokens,
                    )
                    .clicked()
                    {
                        cmds.push(AppCommand::ZoomOut);
                    }

                    // Silence unused metadata warning if not expanded
                    let _ = view.metadata;
                    let _ = view.current_index;
                });
            });
        });
}

fn truncate_middle(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars {
        return s.to_string();
    }
    let head = (max_chars - 3) * 2 / 3;
    let tail = (max_chars - 3) - head;
    let mut out = String::with_capacity(max_chars + 2);
    for c in &chars[..head] {
        out.push(*c);
    }
    out.push('…');
    for c in &chars[chars.len() - tail..] {
        out.push(*c);
    }
    out
}
