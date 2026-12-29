use eframe::egui;

use crate::config::{ShortcutAction, ShortcutMap};
use crate::models::CanvasBackground;
use crate::ui::AppCommand;

/// Right-click context menu shown on the image canvas with keyboard shortcut hints.
pub fn show_context_menu(
    ui: &mut egui::Ui,
    has_image: bool,
    is_favorite: bool,
    canvas_bg: CanvasBackground,
    shortcuts: &ShortcutMap,
    cmds: &mut Vec<AppCommand>,
) {
    ui.set_min_width(210.0);

    if has_image {
        if menu_row(
            ui,
            "Fit to Window",
            &shortcuts.hint(ShortcutAction::ZoomFit),
        ) {
            cmds.push(AppCommand::ZoomFit);
            ui.close();
        }
        if menu_row(
            ui,
            "Actual Size (100%)",
            &shortcuts.hint(ShortcutAction::ZoomActual),
        ) {
            cmds.push(AppCommand::ZoomActual);
            ui.close();
        }
        if menu_row(ui, "Fill Window", &shortcuts.hint(ShortcutAction::ZoomFill)) {
            cmds.push(AppCommand::ZoomFill);
            ui.close();
        }
        if menu_row(ui, "Fit Width", "") {
            cmds.push(AppCommand::ZoomFitWidth);
            ui.close();
        }
        if menu_row(ui, "Fit Height", "") {
            cmds.push(AppCommand::ZoomFitHeight);
            ui.close();
        }

        ui.separator();

        if menu_row(
            ui,
            "Rotate Right 90°",
            &shortcuts.hint(ShortcutAction::RotateCw),
        ) {
            cmds.push(AppCommand::RotateCw);
            ui.close();
        }
        if menu_row(
            ui,
            "Rotate Left 90°",
            &shortcuts.hint(ShortcutAction::RotateCcw),
        ) {
            cmds.push(AppCommand::RotateCcw);
            ui.close();
        }
        if menu_row(
            ui,
            "Flip Horizontal",
            &shortcuts.hint(ShortcutAction::FlipHorizontal),
        ) {
            cmds.push(AppCommand::FlipHorizontal);
            ui.close();
        }
        if menu_row(
            ui,
            "Flip Vertical",
            &shortcuts.hint(ShortcutAction::FlipVertical),
        ) {
            cmds.push(AppCommand::FlipVertical);
            ui.close();
        }

        ui.separator();

        let fav_label = if is_favorite {
            "Remove from Favorites"
        } else {
            "Add to Favorites"
        };
        if menu_row(
            ui,
            fav_label,
            &shortcuts.hint(ShortcutAction::ToggleFavorite),
        ) {
            cmds.push(AppCommand::ToggleFavorite);
            ui.close();
        }
        if menu_row(ui, "Copy Image", &shortcuts.hint(ShortcutAction::CopyImage)) {
            cmds.push(AppCommand::CopyImage);
            ui.close();
        }
        if menu_row(
            ui,
            "Copy File Path",
            &shortcuts.hint(ShortcutAction::CopyPath),
        ) {
            cmds.push(AppCommand::CopyPath);
            ui.close();
        }
        if menu_row(
            ui,
            "Open in Explorer",
            &shortcuts.hint(ShortcutAction::RevealInExplorer),
        ) {
            cmds.push(AppCommand::RevealInExplorer);
            ui.close();
        }
        if menu_row(ui, "Rename…", &shortcuts.hint(ShortcutAction::RenameImage)) {
            cmds.push(AppCommand::PromptRename);
            ui.close();
        }
        if menu_row(ui, "Copy To Folder…", "") {
            cmds.push(AppCommand::PromptCopyToFolder);
            ui.close();
        }
        if menu_row(ui, "Move To Folder…", "") {
            cmds.push(AppCommand::PromptMoveToFolder);
            ui.close();
        }
        if menu_row(
            ui,
            "Save As / Export…",
            &shortcuts.hint(ShortcutAction::SaveAs),
        ) {
            cmds.push(AppCommand::ToggleEditor);
            ui.close();
        }
        if menu_row(ui, "Delete…", &shortcuts.hint(ShortcutAction::DeleteImage)) {
            cmds.push(AppCommand::PromptDelete);
            ui.close();
        }

        ui.separator();
    }

    ui.menu_button("Canvas Background", |ui| {
        for bg in CanvasBackground::all() {
            if ui.selectable_label(canvas_bg == *bg, bg.label()).clicked() {
                cmds.push(AppCommand::SetCanvasBackground(*bg));
                ui.close();
            }
        }
    });

    if menu_row(
        ui,
        "Fullscreen",
        &shortcuts.hint(ShortcutAction::ToggleFullscreen),
    ) {
        cmds.push(AppCommand::ToggleFullscreen);
        ui.close();
    }
    if menu_row(
        ui,
        "Borderless Mode",
        &shortcuts.hint(ShortcutAction::ToggleBorderless),
    ) {
        cmds.push(AppCommand::ToggleBorderless);
        ui.close();
    }
}

fn menu_row(ui: &mut egui::Ui, label: &str, shortcut: &str) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        let resp = ui.add(
            egui::Button::new(label)
                .frame(false)
                .min_size(egui::vec2(140.0, 20.0)),
        );
        if resp.clicked() {
            clicked = true;
        }
        if !shortcut.is_empty() {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(egui::RichText::new(shortcut).monospace().size(10.5).weak());
            });
        }
    });
    clicked
}
