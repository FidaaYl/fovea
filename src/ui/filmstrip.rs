use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Layout, Margin, Rect, RichText, ScrollArea, Sense,
    Stroke, TextureHandle, Vec2,
};

use crate::core::formats::{filter_format_options, format_file_size};
use crate::core::scanner::list_subdirectories;
use crate::models::{BrowseMode, FilterState, ImageEntry, SortOrder};
use crate::ui::AppCommand;
use crate::ui::icons::{Icon, icon_button_sized};
use crate::ui::theme::ThemeTokens;

pub struct FilmstripView<'a> {
    pub entries: &'a [ImageEntry],
    pub current_index: Option<usize>,
    pub thumb_size: f32,
    pub favorites: &'a HashSet<PathBuf>,
    pub active_directory: Option<&'a Path>,
    pub filter: &'a mut FilterState,
    pub search_focus_requested: &'a mut bool,
    pub folder_browser_open: &'a mut bool,
    pub textures: &'a HashMap<PathBuf, TextureHandle>,
    pub scroll_to_active: &'a mut bool,
}

/// Virtualized collapsible thumbnail filmstrip & library bar.
/// Only visible thumbnails (plus a tiny lookahead window) are painted or requested,
/// keeping scrolling smooth even in directories with 5,000+ images.
pub fn show_filmstrip(
    ctx: &egui::Context,
    view: &mut FilmstripView<'_>,
    tokens: &ThemeTokens,
    cmds: &mut Vec<AppCommand>,
    thumb_requests: &mut Vec<PathBuf>,
) {
    let strip_h = (view.thumb_size + 62.0).clamp(112.0, 224.0);
    let frame = Frame::new()
        .fill(tokens.panel_bg)
        .stroke(Stroke::new(0.0_f32, Color32::TRANSPARENT))
        .inner_margin(Margin::symmetric(10, 6));

    egui::TopBottomPanel::bottom("fovea_filmstrip")
        .exact_height(strip_h)
        .frame(frame)
        .show_separator_line(false)
        .show(ctx, |ui| {
            let panel_rect = ui.max_rect();
            ui.painter().line_segment(
                [
                    egui::pos2(panel_rect.left() - 10.0, panel_rect.top() - 6.0),
                    egui::pos2(panel_rect.right() + 10.0, panel_rect.top() - 6.0),
                ],
                Stroke::new(1.0_f32, tokens.border),
            );

            // Top library controls bar (collection tabs, search, format, sort)
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;

                for mode in [
                    BrowseMode::Folder,
                    BrowseMode::Favorites,
                    BrowseMode::Recent,
                ] {
                    let active = view.filter.browse_mode == mode;
                    let text = RichText::new(mode.label()).size(11.5).color(if active {
                        tokens.accent
                    } else {
                        tokens.text_secondary
                    });
                    if ui
                        .add(
                            egui::Button::new(text)
                                .fill(if active {
                                    tokens.accent_soft
                                } else {
                                    Color32::TRANSPARENT
                                })
                                .stroke(if active {
                                    Stroke::new(1.0_f32, tokens.accent.linear_multiply(0.45))
                                } else {
                                    Stroke::NONE
                                })
                                .corner_radius(CornerRadius::same(4))
                                .min_size(Vec2::new(0.0, 22.0)),
                        )
                        .clicked()
                    {
                        cmds.push(AppCommand::SetBrowseMode(mode));
                    }
                }

                // Folder browser toggle when in Folder mode
                if view.filter.browse_mode == BrowseMode::Folder
                    && let Some(dir) = view.active_directory
                {
                    let resp = icon_button_sized(
                        ui,
                        Icon::FolderOpen,
                        *view.folder_browser_open,
                        true,
                        22.0,
                        "Browse subfolders",
                        tokens,
                    );
                    if resp.clicked() {
                        *view.folder_browser_open = !*view.folder_browser_open;
                    }
                    if *view.folder_browser_open {
                        egui::Popup::menu(&resp).show(|ui| {
                            ui.set_min_width(220.0);
                            if let Some(parent) = dir.parent() {
                                if ui.button("↑  Parent Folder").clicked() {
                                    cmds.push(AppCommand::NavigateFolder(parent.to_path_buf()));
                                    *view.folder_browser_open = false;
                                    ui.close();
                                }
                                ui.separator();
                            }
                            let subdirs = list_subdirectories(dir);
                            if subdirs.is_empty() {
                                ui.label(
                                    RichText::new("No subfolders")
                                        .size(11.5)
                                        .color(tokens.text_muted),
                                );
                            } else {
                                ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                                    for sub in subdirs {
                                        let name = sub
                                            .file_name()
                                            .unwrap_or_default()
                                            .to_string_lossy()
                                            .to_string();
                                        if ui.selectable_label(false, name).clicked() {
                                            cmds.push(AppCommand::NavigateFolder(sub));
                                            *view.folder_browser_open = false;
                                            ui.close();
                                        }
                                    }
                                });
                            }
                        });
                    }
                }

                ui.add_space(6.0);

                // Search input
                let search_id = ui.make_persistent_id("fovea_search_input");
                let search_resp = ui.add(
                    egui::TextEdit::singleline(&mut view.filter.search_query)
                        .id(search_id)
                        .hint_text("Search files…")
                        .desired_width(150.0)
                        .margin(Margin::symmetric(6, 3)),
                );
                if *view.search_focus_requested {
                    search_resp.request_focus();
                    *view.search_focus_requested = false;
                }
                if !view.filter.search_query.is_empty()
                    && icon_button_sized(ui, Icon::Close, false, true, 20.0, "Clear search", tokens)
                        .clicked()
                {
                    view.filter.search_query.clear();
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;

                    if icon_button_sized(
                        ui,
                        Icon::Refresh,
                        false,
                        view.filter.browse_mode == BrowseMode::Folder,
                        22.0,
                        "Rescan directory",
                        tokens,
                    )
                    .clicked()
                    {
                        cmds.push(AppCommand::RefreshDirectory);
                    }

                    // Sort direction (custom crisp vector arrow — never relies on Unicode arrow font glyphs)
                    let dir_label = match view.filter.sort_direction {
                        crate::models::SortDirection::Ascending => "Asc",
                        crate::models::SortDirection::Descending => "Desc",
                    };
                    let dir_btn = ui
                        .add(
                            egui::Button::new(
                                RichText::new(dir_label)
                                    .size(10.5)
                                    .color(tokens.text_secondary),
                            )
                            .min_size(Vec2::new(34.0, 22.0)),
                        )
                        .on_hover_text("Toggle Sort Direction");
                    if dir_btn.clicked() {
                        cmds.push(AppCommand::ToggleSortDirection);
                    }

                    // Sort order combo
                    egui::ComboBox::from_id_salt("filmstrip_sort_order")
                        .selected_text(view.filter.sort_order.label())
                        .width(68.0)
                        .height(220.0)
                        .show_ui(ui, |ui| {
                            for order in SortOrder::all() {
                                if ui
                                    .selectable_label(
                                        view.filter.sort_order == *order,
                                        order.label(),
                                    )
                                    .clicked()
                                {
                                    cmds.push(AppCommand::SetSortOrder(*order));
                                }
                            }
                        });

                    // Format filter combo
                    let fmt_label = view
                        .filter
                        .format_filter
                        .as_deref()
                        .and_then(|k| {
                            filter_format_options()
                                .iter()
                                .find(|(_, v)| *v == k)
                                .map(|(lbl, _)| *lbl)
                        })
                        .unwrap_or("All");
                    egui::ComboBox::from_id_salt("filmstrip_format_filter")
                        .selected_text(fmt_label)
                        .width(64.0)
                        .height(240.0)
                        .show_ui(ui, |ui| {
                            for (label, key) in filter_format_options() {
                                let selected =
                                    view.filter.format_filter.as_deref().unwrap_or("") == *key;
                                if ui.selectable_label(selected, *label).clicked() {
                                    let opt = if key.is_empty() {
                                        None
                                    } else {
                                        Some((*key).to_string())
                                    };
                                    cmds.push(AppCommand::SetFormatFilter(opt));
                                }
                            }
                        });

                    // Favorites-only filter chip
                    if view.filter.browse_mode == BrowseMode::Folder
                        && icon_button_sized(
                            ui,
                            if view.filter.favorites_only {
                                Icon::StarFilled
                            } else {
                                Icon::Star
                            },
                            view.filter.favorites_only,
                            true,
                            22.0,
                            "Show Favorites Only",
                            tokens,
                        )
                        .clicked()
                    {
                        cmds.push(AppCommand::ToggleFavoritesOnly);
                    }

                    ui.label(
                        RichText::new(format!("{} items", view.entries.len()))
                            .size(11.0)
                            .color(tokens.text_muted),
                    );
                });
            });

            ui.add_space(6.0);

            if view.entries.is_empty() {
                ui.centered_and_justified(|ui| {
                    let msg = match view.filter.browse_mode {
                        BrowseMode::Favorites => {
                            "No favorites yet — press F on any image to bookmark it."
                        }
                        BrowseMode::Recent => "No recent images yet.",
                        BrowseMode::Folder => {
                            if !view.filter.search_query.is_empty()
                                || view.filter.format_filter.is_some()
                                || view.filter.favorites_only
                            {
                                "No images match the active filter."
                            } else {
                                "No images in this folder."
                            }
                        }
                    };
                    ui.label(RichText::new(msg).size(12.0).color(tokens.text_muted));
                });
                return;
            }

            // Virtualized horizontal thumbnail strip
            let item_w = view.thumb_size + 14.0;
            let item_h = view.thumb_size + 24.0;
            let spacing = 6.0;
            let stride = item_w + spacing;
            let total_w = (view.entries.len() as f32 * stride - spacing).max(1.0);

            let mut scroll_area = ScrollArea::horizontal()
                .id_salt("fovea_filmstrip_scroll")
                .auto_shrink([false, false])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded);

            if *view.scroll_to_active {
                if let Some(idx) = view.current_index {
                    let target_x =
                        (idx as f32 * stride - ui.available_width() * 0.5 + item_w * 0.5).max(0.0);
                    scroll_area = scroll_area.horizontal_scroll_offset(target_x);
                }
                *view.scroll_to_active = false;
            }

            scroll_area.show_viewport(ui, |ui, viewport| {
                let (container, _) =
                    ui.allocate_exact_size(Vec2::new(total_w, item_h), Sense::hover());

                let first_vis = ((viewport.left() / stride).floor() as isize - 2).max(0) as usize;
                let last_vis =
                    ((viewport.right() / stride).ceil() as usize + 3).min(view.entries.len());
                let lookahead_start = first_vis.saturating_sub(6);
                let lookahead_end = (last_vis + 8).min(view.entries.len());

                // Pre-request nearby thumbnails inside the visible window
                for entry in &view.entries[lookahead_start..lookahead_end] {
                    if !view.textures.contains_key(&entry.path) {
                        thumb_requests.push(entry.path.clone());
                    }
                }

                for idx in first_vis..last_vis {
                    let entry = &view.entries[idx];
                    let x = container.left() + idx as f32 * stride;
                    let rect = Rect::from_min_size(
                        egui::pos2(x, container.top()),
                        Vec2::new(item_w, item_h),
                    );
                    let resp = ui.interact(rect, ui.id().with(("thumb", idx)), Sense::click());

                    let is_active = view.current_index == Some(idx);
                    let is_fav = view.favorites.contains(&entry.path);

                    let painter = ui.painter();
                    let bg = if is_active {
                        tokens.accent_soft
                    } else if resp.hovered() {
                        tokens.surface_hover
                    } else {
                        tokens.input_bg
                    };
                    let border = if is_active {
                        Stroke::new(1.5_f32, tokens.accent)
                    } else if resp.hovered() {
                        Stroke::new(1.0_f32, tokens.border_strong)
                    } else {
                        Stroke::new(1.0_f32, tokens.border)
                    };

                    painter.rect_filled(rect, CornerRadius::same(5), bg);

                    // Thumbnail image area
                    let img_box = Rect::from_min_size(
                        egui::pos2(rect.left() + 4.0, rect.top() + 4.0),
                        Vec2::new(item_w - 8.0, view.thumb_size - 4.0),
                    );

                    if let Some(tex) = view.textures.get(&entry.path) {
                        let tsize = tex.size_vec2();
                        let scale = (img_box.width() / tsize.x.max(1.0))
                            .min(img_box.height() / tsize.y.max(1.0));
                        let draw_rect = Rect::from_center_size(img_box.center(), tsize * scale);
                        painter.image(
                            tex.id(),
                            draw_rect,
                            Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    } else {
                        // Clean neutral placeholder with extension tag
                        painter.rect_filled(
                            img_box,
                            CornerRadius::same(3),
                            tokens.surface_hover.linear_multiply(0.55),
                        );
                        painter.text(
                            img_box.center(),
                            egui::Align2::CENTER_CENTER,
                            entry.extension.to_ascii_uppercase(),
                            egui::FontId::monospace(10.0),
                            tokens.text_muted,
                        );
                    }

                    // Favorite indicator dot
                    if is_fav {
                        painter.circle_filled(
                            egui::pos2(rect.right() - 8.0, rect.top() + 8.0),
                            3.0,
                            tokens.accent,
                        );
                    }

                    // Crisp truncated filename below thumbnail
                    let max_chars = ((item_w / 6.2).floor() as usize).max(6);
                    let short_name = truncate_end(&entry.file_name, max_chars);
                    painter.text(
                        egui::pos2(rect.center().x, rect.bottom() - 10.5),
                        egui::Align2::CENTER_CENTER,
                        short_name,
                        egui::FontId::proportional(10.0),
                        if is_active {
                            tokens.text_primary
                        } else {
                            tokens.text_secondary
                        },
                    );

                    painter.rect_stroke(
                        rect,
                        CornerRadius::same(5),
                        border,
                        egui::StrokeKind::Inside,
                    );

                    let resp = if resp.hovered() {
                        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text(format!(
                                "{}\n{}",
                                entry.file_name,
                                format_file_size(entry.file_size)
                            ))
                    } else {
                        resp
                    };
                    if resp.clicked() {
                        cmds.push(AppCommand::SelectIndex(idx));
                    }
                }
            });
        });
}

fn truncate_end(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
    out.push('…');
    out
}
