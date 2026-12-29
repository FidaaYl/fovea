use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};

use crate::config::{Settings, ShortcutAction};
use crate::core::cache::{ImageCache, preload_neighbors};
use crate::core::editor::{apply_adjustments, export_image};
use crate::core::file_ops::{
    copy_file_to_dir, copy_image_to_clipboard, copy_path_to_clipboard, delete_file,
    move_file_to_dir, rename_file, reveal_in_explorer,
};
use crate::core::formats::{ExportFormat, is_image_path};
use crate::core::scanner::{entries_from_paths, filter_and_sort};
use crate::core::thumbnails::ThumbnailManager;
use crate::core::workers::WorkerPool;
use crate::models::{
    AppNotification, BrowseMode, CropRect, DecodedImage, EditAdjustments, FilterState, ImageEntry,
    ThemeMode, ToastKind, ViewState, ZoomMode,
};
use crate::ui::AppCommand;
use crate::ui::canvas::{CanvasView, show_canvas};
use crate::ui::editor_panel::show_editor_panel;
use crate::ui::filmstrip::{FilmstripView, show_filmstrip};
use crate::ui::inspector::show_inspector;
use crate::ui::modals::{ModalState, SettingsTab, show_modals};
use crate::ui::notifications::show_notifications;
use crate::ui::statusbar::{StatusBarView, show_statusbar};
use crate::ui::theme::ThemeTokens;
use crate::ui::toolbar::{ToolbarView, show_toolbar};

/// Startup launch options parsed from CLI arguments.
#[derive(Debug, Default, Clone)]
pub struct LaunchOptions {
    pub initial_path: Option<PathBuf>,
    pub theme_override: Option<ThemeMode>,
    pub open_inspector: Option<bool>,
    pub open_editor: Option<bool>,
    pub show_filmstrip: Option<bool>,
    pub fullscreen: bool,
    pub open_settings: bool,
    pub screenshot_path: Option<PathBuf>,
    pub window_size: Option<[f32; 2]>,
}

/// Core Fovea desktop application state and frame loop.
pub struct FoveaApp {
    settings: Settings,
    tokens: ThemeTokens,
    workers: WorkerPool,
    cache: ImageCache,
    thumbnails: ThumbnailManager,
    thumb_textures: HashMap<PathBuf, TextureHandle>,

    active_directory: Option<PathBuf>,
    all_entries: Vec<ImageEntry>,
    filtered_entries: Vec<ImageEntry>,
    filter: FilterState,
    current_index: Option<usize>,
    pending_target_path: Option<PathBuf>,
    load_generation: u64,

    active_image: Option<DecodedImage>,
    active_texture: Option<TextureHandle>,
    active_error: Option<String>,
    is_loading: bool,

    // Animation playback
    anim_frame_index: usize,
    anim_last_advance: Instant,

    // Non-destructive edits
    adjustments: EditAdjustments,
    edit_dirty_preview: bool,
    last_edit_time: Option<Instant>,
    crop_mode: bool,
    crop_aspect: Option<f32>,
    export_format: ExportFormat,
    jpeg_quality: u8,

    // View state & chrome
    view_state: ViewState,
    show_editor: bool,
    is_fullscreen: bool,
    is_borderless: bool,
    is_slideshow: bool,
    slideshow_last_advance: Instant,
    search_focus_requested: bool,
    folder_browser_open: bool,
    scroll_to_active: bool,
    last_frame_time: Instant,
    last_settings_save: Instant,
    settings_dirty: bool,
    window_geometry_dirty: bool,
    first_frame_done: bool,
    screenshot_path: Option<PathBuf>,
    screenshot_requested: bool,
    screenshot_ready_frames: u32,
    screenshot_done: bool,

    modals: ModalState,
    notifications: Vec<AppNotification>,
    favorites_set: HashSet<PathBuf>,
    random_seed: u64,
}

impl FoveaApp {
    pub fn new(cc: &eframe::CreationContext<'_>, opts: LaunchOptions) -> Self {
        let mut settings = Settings::load();
        if let Some(theme) = opts.theme_override {
            settings.theme = theme;
        }
        if let Some(insp) = opts.open_inspector {
            settings.show_inspector = insp;
        }
        if let Some(fs) = opts.show_filmstrip {
            settings.show_filmstrip = fs;
        }

        let tokens = ThemeTokens::from_mode(settings.theme);
        tokens.apply(&cc.egui_ctx);

        let favorites_set: HashSet<PathBuf> = settings.favorites.iter().cloned().collect();
        let cache = ImageCache::new(settings.memory_cache_mb);
        let filter = FilterState {
            sort_order: settings.sort_order,
            sort_direction: settings.sort_direction,
            ..Default::default()
        };

        let mut app = Self {
            settings,
            tokens,
            workers: WorkerPool::new(),
            cache,
            thumbnails: ThumbnailManager::new(),
            thumb_textures: HashMap::new(),
            active_directory: None,
            all_entries: Vec::new(),
            filtered_entries: Vec::new(),
            filter,
            current_index: None,
            pending_target_path: None,
            load_generation: 0,
            active_image: None,
            active_texture: None,
            active_error: None,
            is_loading: false,
            anim_frame_index: 0,
            anim_last_advance: Instant::now(),
            adjustments: EditAdjustments::default(),
            edit_dirty_preview: false,
            last_edit_time: None,
            crop_mode: false,
            crop_aspect: None,
            export_format: ExportFormat::Png,
            jpeg_quality: 92,
            view_state: ViewState::default(),
            show_editor: opts.open_editor.unwrap_or(false),
            is_fullscreen: opts.fullscreen,
            is_borderless: false,
            is_slideshow: false,
            slideshow_last_advance: Instant::now(),
            search_focus_requested: false,
            folder_browser_open: false,
            scroll_to_active: false,
            last_frame_time: Instant::now(),
            last_settings_save: Instant::now(),
            settings_dirty: false,
            window_geometry_dirty: false,
            first_frame_done: false,
            screenshot_path: opts.screenshot_path,
            screenshot_requested: false,
            screenshot_ready_frames: 0,
            screenshot_done: false,
            modals: ModalState {
                settings_open: opts.open_settings,
                ..Default::default()
            },
            notifications: Vec::new(),
            favorites_set,
            random_seed: 0x9E37_79B9_7F4A_7C15,
        };

        if let Some(path) = opts.initial_path {
            app.open_path(&path);
        } else if app.screenshot_path.is_none()
            && let Some(last_dir) = app.settings.last_directory.clone()
            && last_dir.is_dir()
        {
            app.active_directory = Some(last_dir.clone());
            app.workers.request_scan(last_dir);
        }

        if opts.fullscreen {
            cc.egui_ctx
                .send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
        }

        app
    }

    fn notify(&mut self, msg: impl Into<String>, kind: ToastKind) {
        self.notifications.push(AppNotification::new(msg, kind));
    }

    fn mark_settings_dirty(&mut self) {
        self.settings_dirty = true;
    }

    fn open_path(&mut self, path: &Path) {
        if path.is_dir() {
            self.filter.browse_mode = BrowseMode::Folder;
            self.active_directory = Some(path.to_path_buf());
            self.settings.last_directory = Some(path.to_path_buf());
            self.mark_settings_dirty();
            self.pending_target_path = None;
            self.workers.request_scan(path.to_path_buf());
            return;
        }

        if !path.is_file() {
            self.notify(
                format!("File not found: {}", path.display()),
                ToastKind::Error,
            );
            return;
        }

        let target = path.to_path_buf();
        self.settings.add_recent(&target);
        self.mark_settings_dirty();

        if let Some(parent) = target.parent() {
            let parent_buf = parent.to_path_buf();
            self.filter.browse_mode = BrowseMode::Folder;
            let same_dir = self.active_directory.as_deref() == Some(parent);
            self.active_directory = Some(parent_buf.clone());
            self.settings.last_directory = Some(parent_buf.clone());
            if !same_dir || self.all_entries.is_empty() {
                self.pending_target_path = Some(target.clone());
                self.workers.request_scan(parent_buf);
            } else if let Some(idx) = self.filtered_entries.iter().position(|e| e.path == target) {
                self.current_index = Some(idx);
                self.scroll_to_active = true;
            }
        }

        self.load_image(target);
    }

    fn load_image(&mut self, path: PathBuf) {
        self.load_generation = self.load_generation.wrapping_add(1);
        self.active_error = None;
        self.adjustments.reset();
        self.crop_mode = false;
        self.edit_dirty_preview = false;
        self.anim_frame_index = 0;
        self.anim_last_advance = Instant::now();
        self.slideshow_last_advance = Instant::now();
        self.view_state.reset_view();

        if let Some(cached) = self.cache.get(&path) {
            self.is_loading = false;
            self.set_active_image_pending_texture(cached);
            self.schedule_preloads();
            return;
        }

        self.is_loading = true;
        self.workers.request_decode(path, self.load_generation);
    }

    fn set_active_image_pending_texture(&mut self, image: DecodedImage) {
        let should_fade = self.settings.smooth_transitions && self.active_image.is_some();
        self.active_image = Some(image);
        self.active_texture = None;
        self.anim_frame_index = 0;
        self.anim_last_advance = Instant::now();
        self.view_state.fade_alpha = if should_fade { 0.15 } else { 1.0 };
    }

    fn ensure_active_texture(&mut self, ctx: &egui::Context) {
        if self.active_texture.is_some() {
            return;
        }
        let Some(ref img) = self.active_image else {
            return;
        };
        let frame_idx = self
            .anim_frame_index
            .min(img.frames.len().saturating_sub(1));
        let frame = &img.frames[frame_idx];

        let color_img = if self.adjustments.is_identity() {
            ColorImage::from_rgba_unmultiplied(
                [frame.width as usize, frame.height as usize],
                frame.pixels.as_ref(),
            )
        } else {
            let edited = apply_adjustments(frame, &self.adjustments);
            let (w, h) = edited.dimensions();
            ColorImage::from_rgba_unmultiplied([w as usize, h as usize], edited.as_raw())
        };

        let opts = if self.settings.smooth_scaling {
            TextureOptions::LINEAR
        } else {
            TextureOptions::NEAREST
        };
        self.active_texture = Some(ctx.load_texture("fovea_active_image", color_img, opts));
    }

    fn rebuild_active_texture(&mut self) {
        self.active_texture = None;
    }

    fn schedule_preloads(&mut self) {
        let Some(idx) = self.current_index else {
            return;
        };
        let targets = preload_neighbors(self.filtered_entries.len(), idx, 2);
        for t in targets {
            if let Some(entry) = self.filtered_entries.get(t)
                && !self.cache.contains(&entry.path)
            {
                self.workers
                    .request_preload(entry.path.clone(), self.load_generation);
            }
        }
    }

    fn rebuild_filtered(&mut self) {
        let active_path = self.current_path();
        let source = match self.filter.browse_mode {
            BrowseMode::Folder => self.all_entries.clone(),
            BrowseMode::Favorites => entries_from_paths(&self.settings.favorites),
            BrowseMode::Recent => entries_from_paths(&self.settings.recent_files),
        };
        self.filtered_entries = filter_and_sort(&source, &self.filter, &self.favorites_set);
        if let Some(path) = active_path {
            self.current_index = self.filtered_entries.iter().position(|e| e.path == path);
        } else if !self.filtered_entries.is_empty() && self.current_index.is_none() {
            self.current_index = Some(0);
        }
    }

    fn current_path(&self) -> Option<PathBuf> {
        self.active_image
            .as_ref()
            .map(|i| i.path.clone())
            .or_else(|| {
                self.current_index
                    .and_then(|i| self.filtered_entries.get(i))
                    .map(|e| e.path.clone())
            })
    }

    fn current_file_name(&self) -> Option<String> {
        self.current_path()
            .and_then(|p| p.file_name().map(|s| s.to_string_lossy().to_string()))
    }

    fn select_index(&mut self, index: usize) {
        if let Some(entry) = self.filtered_entries.get(index) {
            let path = entry.path.clone();
            self.current_index = Some(index);
            self.scroll_to_active = true;
            self.settings.add_recent(&path);
            self.mark_settings_dirty();
            self.load_image(path);
        }
    }

    fn navigate_step(&mut self, delta: isize) {
        let len = self.filtered_entries.len();
        if len == 0 {
            return;
        }
        let next = match self.current_index {
            Some(i) => (i as isize + delta).rem_euclid(len as isize) as usize,
            None => 0,
        };
        self.select_index(next);
    }

    fn navigate_random(&mut self) {
        let len = self.filtered_entries.len();
        if len <= 1 {
            return;
        }
        // Lightweight xorshift64 PRNG (zero extra crate)
        let mut x = self.random_seed;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.random_seed = x;
        let mut next = (x as usize) % len;
        if Some(next) == self.current_index {
            next = (next + 1) % len;
        }
        self.select_index(next);
    }

    fn apply_theme(&mut self, ctx: &egui::Context, mode: ThemeMode) {
        self.settings.theme = mode;
        self.tokens = ThemeTokens::from_mode(mode);
        self.tokens.apply(ctx);
        self.mark_settings_dirty();
    }

    fn handle_commands(&mut self, ctx: &egui::Context, cmds: Vec<AppCommand>) {
        for cmd in cmds {
            match cmd {
                AppCommand::OpenFileDialog => {
                    let mut dialog = rfd::FileDialog::new().add_filter(
                        "Images",
                        &[
                            "jpg", "jpeg", "png", "webp", "gif", "bmp", "tif", "tiff", "ico",
                            "svg", "qoi", "tga", "hdr", "ppm", "pgm", "pbm", "pnm", "dds", "ff",
                        ],
                    );
                    if let Some(ref dir) = self.active_directory {
                        dialog = dialog.set_directory(dir);
                    }
                    if let Some(path) = dialog.pick_file() {
                        self.open_path(&path);
                    }
                }
                AppCommand::OpenFolderDialog => {
                    let mut dialog = rfd::FileDialog::new();
                    if let Some(ref dir) = self.active_directory {
                        dialog = dialog.set_directory(dir);
                    }
                    if let Some(dir) = dialog.pick_folder() {
                        self.open_path(&dir);
                    }
                }
                AppCommand::OpenPath(p) => self.open_path(&p),
                AppCommand::PrevImage => self.navigate_step(-1),
                AppCommand::NextImage => self.navigate_step(1),
                AppCommand::FirstImage => {
                    if !self.filtered_entries.is_empty() {
                        self.select_index(0);
                    }
                }
                AppCommand::LastImage => {
                    if !self.filtered_entries.is_empty() {
                        self.select_index(self.filtered_entries.len() - 1);
                    }
                }
                AppCommand::RandomImage => self.navigate_random(),
                AppCommand::SelectIndex(idx) => self.select_index(idx),
                AppCommand::ToggleSlideshow => {
                    self.is_slideshow = !self.is_slideshow;
                    self.slideshow_last_advance = Instant::now();
                    self.notify(
                        if self.is_slideshow {
                            "Slideshow started"
                        } else {
                            "Slideshow paused"
                        },
                        ToastKind::Info,
                    );
                }
                AppCommand::ZoomIn => {
                    self.view_state.zoom_mode = ZoomMode::Custom;
                    self.view_state.zoom_factor =
                        (self.view_state.zoom_factor * 1.25).clamp(0.05, 32.0);
                }
                AppCommand::ZoomOut => {
                    self.view_state.zoom_mode = ZoomMode::Custom;
                    self.view_state.zoom_factor =
                        (self.view_state.zoom_factor / 1.25).clamp(0.05, 32.0);
                }
                AppCommand::ZoomFit => {
                    self.view_state.zoom_mode = ZoomMode::Fit;
                    self.view_state.pan_offset = [0.0, 0.0];
                }
                AppCommand::ZoomActual => {
                    self.view_state.zoom_mode = ZoomMode::Actual;
                    self.view_state.zoom_factor = 1.0;
                    self.view_state.pan_offset = [0.0, 0.0];
                }
                AppCommand::ZoomFill => {
                    self.view_state.zoom_mode = ZoomMode::Fill;
                    self.view_state.pan_offset = [0.0, 0.0];
                }
                AppCommand::ZoomFitWidth => {
                    self.view_state.zoom_mode = ZoomMode::FitWidth;
                    self.view_state.pan_offset = [0.0, 0.0];
                }
                AppCommand::ZoomFitHeight => {
                    self.view_state.zoom_mode = ZoomMode::FitHeight;
                    self.view_state.pan_offset = [0.0, 0.0];
                }
                AppCommand::RotateCw => {
                    self.adjustments.rotate_cw();
                    self.rebuild_active_texture();
                }
                AppCommand::RotateCcw => {
                    self.adjustments.rotate_ccw();
                    self.rebuild_active_texture();
                }
                AppCommand::FlipHorizontal => {
                    self.adjustments.flip_horizontal = !self.adjustments.flip_horizontal;
                    self.rebuild_active_texture();
                }
                AppCommand::FlipVertical => {
                    self.adjustments.flip_vertical = !self.adjustments.flip_vertical;
                    self.rebuild_active_texture();
                }
                AppCommand::ResetEdits => {
                    self.adjustments.reset();
                    self.crop_mode = false;
                    self.rebuild_active_texture();
                    self.notify("Adjustments reset", ToastKind::Info);
                }
                AppCommand::ToggleCropMode => {
                    self.crop_mode = !self.crop_mode;
                    if self.crop_mode && self.adjustments.crop.is_none() {
                        self.adjustments.crop = Some(CropRect {
                            x: 0.1,
                            y: 0.1,
                            width: 0.8,
                            height: 0.8,
                        });
                    }
                    if !self.crop_mode {
                        self.rebuild_active_texture();
                    }
                }
                AppCommand::SetCropAspect(ratio) => {
                    self.crop_aspect = ratio;
                    if let (Some(r), Some(img)) = (ratio, self.active_image.as_ref()) {
                        let f = img.primary_frame();
                        let img_ratio = f.width as f32 / f.height.max(1) as f32;
                        let mut w = 0.8_f32;
                        let mut h = (w * img_ratio) / r;
                        if h > 0.85 {
                            h = 0.85;
                            w = (h * r) / img_ratio;
                        }
                        self.adjustments.crop = Some(
                            CropRect {
                                x: (1.0 - w) * 0.5,
                                y: (1.0 - h) * 0.5,
                                width: w,
                                height: h,
                            }
                            .clamped(),
                        );
                    }
                }
                AppCommand::ApplyCropReset => {
                    self.adjustments.crop = None;
                    self.crop_mode = false;
                    self.rebuild_active_texture();
                }
                AppCommand::EditsChanged => {
                    self.edit_dirty_preview = true;
                    self.last_edit_time = Some(Instant::now());
                }
                AppCommand::ExportImage(fmt, quality) => {
                    self.prompt_export(fmt, quality);
                }
                AppCommand::ToggleFavorite => {
                    if let Some(path) = self.current_path() {
                        let added = self.settings.toggle_favorite(&path);
                        if added {
                            self.favorites_set.insert(path);
                            self.notify("Added to favorites", ToastKind::Success);
                        } else {
                            self.favorites_set.remove(&path);
                            self.notify("Removed from favorites", ToastKind::Info);
                        }
                        self.mark_settings_dirty();
                        if self.filter.favorites_only
                            || self.filter.browse_mode == BrowseMode::Favorites
                        {
                            self.rebuild_filtered();
                        }
                    }
                }
                AppCommand::CopyImage => {
                    if let Some(ref img) = self.active_image {
                        let frame = img.primary_frame();
                        let res = if self.adjustments.is_identity() {
                            copy_image_to_clipboard(
                                frame.width,
                                frame.height,
                                frame.pixels.as_ref(),
                            )
                        } else {
                            let edited = apply_adjustments(frame, &self.adjustments);
                            let (w, h) = edited.dimensions();
                            copy_image_to_clipboard(w, h, edited.as_raw())
                        };
                        match res {
                            Ok(()) => self.notify("Image copied to clipboard", ToastKind::Success),
                            Err(e) => self.notify(e.to_string(), ToastKind::Error),
                        }
                    }
                }
                AppCommand::CopyPath => {
                    if let Some(path) = self.current_path() {
                        match copy_path_to_clipboard(&path) {
                            Ok(()) => self.notify("File path copied", ToastKind::Success),
                            Err(e) => self.notify(e.to_string(), ToastKind::Error),
                        }
                    }
                }
                AppCommand::RevealInExplorer => {
                    if let Some(path) = self.current_path()
                        && let Err(e) = reveal_in_explorer(&path)
                    {
                        self.notify(e.to_string(), ToastKind::Error);
                    }
                }
                AppCommand::PromptRename => {
                    if let Some(name) = self.current_file_name() {
                        self.modals.rename_input = name;
                        self.modals.rename_error = None;
                        self.modals.rename_open = true;
                    }
                }
                AppCommand::PromptDelete => {
                    if self.current_path().is_some() {
                        if self.settings.confirm_delete {
                            self.modals.delete_open = true;
                        } else {
                            self.execute_delete();
                        }
                    }
                }
                AppCommand::PromptCopyToFolder => self.prompt_transfer(false),
                AppCommand::PromptMoveToFolder => self.prompt_transfer(true),
                AppCommand::ToggleFilmstrip => {
                    self.settings.show_filmstrip = !self.settings.show_filmstrip;
                    self.mark_settings_dirty();
                }
                AppCommand::ToggleInspector => {
                    self.settings.show_inspector = !self.settings.show_inspector;
                    if self.settings.show_inspector {
                        self.show_editor = false;
                    }
                    self.mark_settings_dirty();
                }
                AppCommand::ToggleEditor => {
                    self.show_editor = !self.show_editor;
                    if self.show_editor {
                        self.settings.show_inspector = false;
                    }
                }
                AppCommand::ToggleFullscreen => {
                    self.is_fullscreen = !self.is_fullscreen;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.is_fullscreen));
                }
                AppCommand::ToggleBorderless => {
                    self.is_borderless = !self.is_borderless;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(!self.is_borderless));
                }
                AppCommand::CycleTheme => {
                    let next = match self.settings.theme {
                        ThemeMode::Dark => ThemeMode::Light,
                        ThemeMode::Light => ThemeMode::System,
                        ThemeMode::System => ThemeMode::Dark,
                    };
                    self.apply_theme(ctx, next);
                    self.notify(format!("Theme: {}", next.label()), ToastKind::Info);
                }
                AppCommand::SetTheme(mode) => self.apply_theme(ctx, mode),
                AppCommand::SetCanvasBackground(bg) => {
                    self.settings.canvas_background = bg;
                    self.mark_settings_dirty();
                }
                AppCommand::SetBrowseMode(mode) => {
                    self.filter.browse_mode = mode;
                    self.rebuild_filtered();
                }
                AppCommand::SetFormatFilter(fmt) => {
                    self.filter.format_filter = fmt;
                    self.rebuild_filtered();
                }
                AppCommand::SetSortOrder(order) => {
                    self.filter.sort_order = order;
                    self.settings.sort_order = order;
                    self.mark_settings_dirty();
                    self.rebuild_filtered();
                }
                AppCommand::ToggleSortDirection => {
                    self.filter.sort_direction.toggle();
                    self.settings.sort_direction = self.filter.sort_direction;
                    self.mark_settings_dirty();
                    self.rebuild_filtered();
                }
                AppCommand::ToggleFavoritesOnly => {
                    self.filter.favorites_only = !self.filter.favorites_only;
                    self.rebuild_filtered();
                }
                AppCommand::NavigateFolder(dir) => {
                    self.open_path(&dir);
                }
                AppCommand::RefreshDirectory => {
                    if let Some(dir) = self.active_directory.clone() {
                        self.thumbnails.clear_failed();
                        self.workers.request_scan(dir);
                        self.notify("Directory rescanned", ToastKind::Info);
                    }
                }
                AppCommand::OpenSettings => {
                    self.modals.settings_open = true;
                }
                AppCommand::OpenShortcutsHelp => {
                    self.modals.settings_open = true;
                    self.modals.settings_tab = SettingsTab::Shortcuts;
                }
                AppCommand::OpenAbout => {
                    self.modals.about_open = true;
                }
            }
        }
    }

    fn execute_rename(&mut self, new_name: &str) {
        let Some(old_path) = self.current_path() else {
            return;
        };
        match rename_file(&old_path, new_name) {
            Ok(new_path) => {
                self.modals.rename_open = false;
                self.modals.rename_error = None;
                self.cache.rename(&old_path, &new_path);
                self.thumbnails.forget(&old_path);
                if let Some(tex) = self.thumb_textures.remove(&old_path) {
                    self.thumb_textures.insert(new_path.clone(), tex);
                }
                self.settings
                    .update_path_references(&old_path, Some(&new_path));
                self.favorites_set = self.settings.favorites.iter().cloned().collect();
                self.mark_settings_dirty();

                if let Some(ref mut img) = self.active_image
                    && img.path == old_path
                {
                    img.path = new_path.clone();
                    img.metadata.path = new_path.clone();
                    if let Some(n) = new_path
                        .file_name()
                        .map(|s| s.to_string_lossy().to_string())
                    {
                        img.metadata.file_name = n;
                    }
                }
                if let Some(dir) = self.active_directory.clone() {
                    self.pending_target_path = Some(new_path);
                    self.workers.request_scan(dir);
                }
                self.notify("File renamed", ToastKind::Success);
            }
            Err(e) => {
                self.modals.rename_error = Some(e.to_string());
            }
        }
    }

    fn execute_delete(&mut self) {
        let Some(path) = self.current_path() else {
            return;
        };
        let old_idx = self.current_index.unwrap_or(0);
        match delete_file(&path, self.settings.use_recycle_bin) {
            Ok(()) => {
                self.cache.remove(&path);
                self.thumbnails.forget(&path);
                self.thumb_textures.remove(&path);
                self.settings.update_path_references(&path, None);
                self.favorites_set = self.settings.favorites.iter().cloned().collect();
                self.mark_settings_dirty();

                self.all_entries.retain(|e| e.path != path);
                self.filtered_entries.retain(|e| e.path != path);
                self.active_image = None;
                self.active_texture = None;

                if !self.filtered_entries.is_empty() {
                    let next = old_idx.min(self.filtered_entries.len() - 1);
                    self.select_index(next);
                } else {
                    self.current_index = None;
                }
                self.notify(
                    if self.settings.use_recycle_bin {
                        "Moved to Recycle Bin"
                    } else {
                        "File deleted"
                    },
                    ToastKind::Success,
                );
            }
            Err(e) => self.notify(e.to_string(), ToastKind::Error),
        }
    }

    fn prompt_transfer(&mut self, is_move: bool) {
        let Some(src) = self.current_path() else {
            return;
        };
        let Some(dest_dir) = rfd::FileDialog::new().pick_folder() else {
            return;
        };
        let res = if is_move {
            move_file_to_dir(&src, &dest_dir)
        } else {
            copy_file_to_dir(&src, &dest_dir)
        };
        match res {
            Ok(dest) => {
                if is_move {
                    self.cache.remove(&src);
                    self.settings.update_path_references(&src, Some(&dest));
                    self.favorites_set = self.settings.favorites.iter().cloned().collect();
                    self.mark_settings_dirty();
                    self.all_entries.retain(|e| e.path != src);
                    self.filtered_entries.retain(|e| e.path != src);
                    self.active_image = None;
                    self.active_texture = None;
                    if let Some(i) = self.current_index {
                        if !self.filtered_entries.is_empty() {
                            self.select_index(i.min(self.filtered_entries.len() - 1));
                        } else {
                            self.current_index = None;
                        }
                    }
                    self.notify(
                        format!("Moved to {}", dest_dir.display()),
                        ToastKind::Success,
                    );
                } else {
                    self.notify(format!("Copied to {}", dest.display()), ToastKind::Success);
                }
            }
            Err(e) => self.notify(e.to_string(), ToastKind::Error),
        }
    }

    fn prompt_export(&mut self, format: ExportFormat, quality: u8) {
        let Some(ref img) = self.active_image else {
            return;
        };
        let stem = img
            .path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "image".to_string());
        let suggested = format!("{}_edited.{}", stem, format.extension());

        let mut dialog = rfd::FileDialog::new()
            .set_file_name(&suggested)
            .add_filter(format.label(), &[format.extension()]);
        if let Some(parent) = img.path.parent() {
            dialog = dialog.set_directory(parent);
        }
        let Some(dest) = dialog.save_file() else {
            return;
        };
        let rendered = apply_adjustments(img.primary_frame(), &self.adjustments);
        match export_image(&rendered, &dest, format, quality) {
            Ok(()) => {
                self.notify(
                    format!(
                        "Exported {}",
                        dest.file_name().unwrap_or_default().to_string_lossy()
                    ),
                    ToastKind::Success,
                );
                if dest.parent() == self.active_directory.as_deref()
                    && let Some(dir) = self.active_directory.clone()
                {
                    self.workers.request_scan(dir);
                }
            }
            Err(e) => self.notify(e.to_string(), ToastKind::Error),
        }
    }

    fn poll_background(&mut self, ctx: &egui::Context) {
        // Scan results
        for scan in self.workers.poll_scans() {
            if self.active_directory.as_ref() == Some(&scan.directory) {
                self.all_entries = scan.entries;
                self.rebuild_filtered();
                if let Some(target) = self.pending_target_path.take() {
                    self.current_index =
                        self.filtered_entries.iter().position(|e| e.path == target);
                    self.scroll_to_active = true;
                } else if self.active_image.is_none() && !self.filtered_entries.is_empty() {
                    self.select_index(0);
                }
            }
        }

        // Decode results
        for resp in self.workers.poll_decodes() {
            match resp.result {
                Ok(decoded) => {
                    let is_current = !resp.is_preload && resp.generation == self.load_generation;
                    let pinned = if is_current {
                        Some(decoded.path.as_path())
                    } else {
                        self.active_image.as_ref().map(|i| i.path.as_path())
                    };
                    self.cache.insert(decoded.clone(), pinned);

                    if is_current {
                        self.is_loading = false;
                        self.active_error = None;
                        self.set_active_image_pending_texture(decoded);
                        self.schedule_preloads();
                    }
                }
                Err(err) => {
                    if !resp.is_preload && resp.generation == self.load_generation {
                        self.is_loading = false;
                        self.active_image = None;
                        self.active_texture = None;
                        self.active_error = Some(err.to_string());
                    }
                }
            }
        }

        // Thumbnail results -> GPU texture upload
        for thumb in self.thumbnails.drain_ready() {
            let color = ColorImage::from_rgba_unmultiplied(
                [thumb.width as usize, thumb.height as usize],
                &thumb.pixels,
            );
            let tex = ctx.load_texture(
                format!("thumb:{}", thumb.path.display()),
                color,
                TextureOptions::LINEAR,
            );
            self.thumb_textures.insert(thumb.path, tex);
        }

        for evicted in self.thumbnails.evict_excess() {
            self.thumb_textures.remove(&evicted);
        }
    }

    fn handle_keyboard(&mut self, ctx: &egui::Context, cmds: &mut Vec<AppCommand>) {
        if ctx.wants_keyboard_input()
            || self.modals.rename_open
            || self.modals.capturing_shortcut.is_some()
        {
            return;
        }

        let escape_pressed = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        if escape_pressed {
            if self.is_fullscreen {
                cmds.push(AppCommand::ToggleFullscreen);
                return;
            } else if self.crop_mode {
                self.crop_mode = false;
                self.rebuild_active_texture();
                return;
            }
        }

        let mut matched: Option<ShortcutAction> = None;
        ctx.input(|i| {
            for event in &i.events {
                if let egui::Event::Key {
                    key,
                    pressed: true,
                    repeat: false,
                    modifiers,
                    ..
                } = *event
                {
                    for (action, binding) in &self.settings.shortcuts.bindings {
                        if binding.matches(key, modifiers) {
                            matched = Some(*action);
                            return;
                        }
                    }
                }
            }
        });

        if let Some(action) = matched {
            let cmd = match action {
                ShortcutAction::OpenFile => AppCommand::OpenFileDialog,
                ShortcutAction::OpenFolder => AppCommand::OpenFolderDialog,
                ShortcutAction::SaveAs => {
                    self.show_editor = true;
                    return;
                }
                ShortcutAction::PrevImage => AppCommand::PrevImage,
                ShortcutAction::NextImage => AppCommand::NextImage,
                ShortcutAction::FirstImage => AppCommand::FirstImage,
                ShortcutAction::LastImage => AppCommand::LastImage,
                ShortcutAction::RandomImage => AppCommand::RandomImage,
                ShortcutAction::ToggleSlideshow => AppCommand::ToggleSlideshow,
                ShortcutAction::ZoomIn => AppCommand::ZoomIn,
                ShortcutAction::ZoomOut => AppCommand::ZoomOut,
                ShortcutAction::ZoomFit => AppCommand::ZoomFit,
                ShortcutAction::ZoomActual => AppCommand::ZoomActual,
                ShortcutAction::ZoomFill => AppCommand::ZoomFill,
                ShortcutAction::ToggleFullscreen => AppCommand::ToggleFullscreen,
                ShortcutAction::ToggleBorderless => AppCommand::ToggleBorderless,
                ShortcutAction::ToggleFilmstrip => AppCommand::ToggleFilmstrip,
                ShortcutAction::ToggleInspector => AppCommand::ToggleInspector,
                ShortcutAction::ToggleEditor => AppCommand::ToggleEditor,
                ShortcutAction::SearchFocus => {
                    self.settings.show_filmstrip = true;
                    self.search_focus_requested = true;
                    return;
                }
                ShortcutAction::ToggleTheme => AppCommand::CycleTheme,
                ShortcutAction::ShowHelp => AppCommand::OpenShortcutsHelp,
                ShortcutAction::RotateCw => AppCommand::RotateCw,
                ShortcutAction::RotateCcw => AppCommand::RotateCcw,
                ShortcutAction::FlipHorizontal => AppCommand::FlipHorizontal,
                ShortcutAction::FlipVertical => AppCommand::FlipVertical,
                ShortcutAction::ToggleFavorite => AppCommand::ToggleFavorite,
                ShortcutAction::CopyImage => AppCommand::CopyImage,
                ShortcutAction::CopyPath => AppCommand::CopyPath,
                ShortcutAction::RevealInExplorer => AppCommand::RevealInExplorer,
                ShortcutAction::RenameImage => AppCommand::PromptRename,
                ShortcutAction::DeleteImage => AppCommand::PromptDelete,
            };
            cmds.push(cmd);
        }
    }

    fn update_animations(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        let dt = now
            .duration_since(self.last_frame_time)
            .as_secs_f32()
            .min(0.1);
        self.last_frame_time = now;

        // Smooth cross-fade transition
        if self.view_state.fade_alpha < 1.0 {
            self.view_state.fade_alpha = (self.view_state.fade_alpha + dt * 7.5).min(1.0);
            ctx.request_repaint();
        }

        // Debounced live edit texture rebuild (keeps dragging sliders buttery smooth)
        if self.edit_dirty_preview
            && !self.crop_mode
            && let Some(t) = self.last_edit_time
        {
            if t.elapsed() >= Duration::from_millis(35) {
                self.edit_dirty_preview = false;
                self.rebuild_active_texture();
            } else {
                ctx.request_repaint_after(Duration::from_millis(35));
            }
        }

        // Animated GIF / WebP playback
        if let Some(ref img) = self.active_image
            && img.frames.len() > 1
            && self.adjustments.is_identity()
        {
            let delay = img.frames[self.anim_frame_index].delay;
            if self.anim_last_advance.elapsed() >= delay {
                self.anim_frame_index = (self.anim_frame_index + 1) % img.frames.len();
                self.anim_last_advance = Instant::now();
                self.active_texture = None;
            }
            ctx.request_repaint_after(delay.min(Duration::from_millis(100)));
        }

        // Slideshow timer
        if self.is_slideshow && !self.filtered_entries.is_empty() {
            let interval = Duration::from_secs_f32(self.settings.slideshow_interval_secs.max(0.5));
            if self.slideshow_last_advance.elapsed() >= interval {
                self.slideshow_last_advance = Instant::now();
                if self.settings.slideshow_shuffle {
                    self.navigate_random();
                } else if self.current_index == Some(self.filtered_entries.len() - 1)
                    && !self.settings.slideshow_loop
                {
                    self.is_slideshow = false;
                    self.notify("Slideshow finished", ToastKind::Info);
                } else {
                    self.navigate_step(1);
                }
            }
            ctx.request_repaint_after(Duration::from_millis(200));
        }
    }

    fn persist_window_geometry(&mut self, ctx: &egui::Context) {
        if self.screenshot_path.is_some() {
            return;
        }
        if !self.first_frame_done {
            self.first_frame_done = true;
            return;
        }
        ctx.input(|i| {
            let vp = i.viewport();
            if let Some(rect) = vp.outer_rect
                && rect.width() >= 400.0
                && rect.height() >= 300.0
                && !self.is_fullscreen
            {
                let g = &mut self.settings.window;
                if (g.x - rect.left()).abs() > 2.0
                    || (g.y - rect.top()).abs() > 2.0
                    || (g.width - rect.width()).abs() > 2.0
                    || (g.height - rect.height()).abs() > 2.0
                {
                    g.x = rect.left();
                    g.y = rect.top();
                    g.width = rect.width();
                    g.height = rect.height();
                    self.window_geometry_dirty = true;
                }
            }
        });

        if (self.settings_dirty || self.window_geometry_dirty)
            && self.last_settings_save.elapsed() >= Duration::from_secs(2)
        {
            self.cache.set_budget_mb(self.settings.memory_cache_mb);
            if let Err(e) = self.settings.save() {
                log::warn!("Failed saving settings: {}", e);
            }
            self.settings_dirty = false;
            self.window_geometry_dirty = false;
            self.last_settings_save = Instant::now();
        }
    }
}

impl eframe::App for FoveaApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Poll async workers & update animations
        self.poll_background(ctx);
        self.update_animations(ctx);
        self.ensure_active_texture(ctx);

        // Track filter mutations inside filmstrip search box
        let prev_query = self.filter.search_query.clone();

        // Handle drag & drop files
        let drag_hovering = ctx.input(|i| !i.raw.hovered_files.is_empty());
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if let Some(first) = dropped.into_iter().next() {
            if first.is_dir() || is_image_path(&first) {
                self.open_path(&first);
            } else {
                self.notify(
                    "Dropped file is not a supported image format",
                    ToastKind::Warning,
                );
            }
        }

        // Update OS window title cleanly
        let title = match self.current_file_name() {
            Some(name) => format!("{} — Fovea", name),
            None => "Fovea".to_string(),
        };
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));

        let mut cmds: Vec<AppCommand> = Vec::new();
        self.handle_keyboard(ctx, &mut cmds);

        let cur_path = self.current_path();
        let is_fav = cur_path
            .as_deref()
            .map(|p| self.favorites_set.contains(p))
            .unwrap_or(false);
        let metadata = self.active_image.as_ref().map(|i| &i.metadata);
        let has_image = self.active_image.is_some();
        let cur_file_name = self.current_file_name();

        // Chrome is hidden automatically during fullscreen for distraction-free viewing
        let show_chrome = !self.is_fullscreen;

        if show_chrome && self.settings.show_toolbar {
            show_toolbar(
                ctx,
                &ToolbarView {
                    has_image,
                    total_images: self.filtered_entries.len(),
                    current_index: self.current_index,
                    file_name: cur_file_name.as_deref(),
                    is_favorite: is_fav,
                    is_slideshow: self.is_slideshow,
                    zoom_percent: self.view_state.zoom_factor,
                    show_filmstrip: self.settings.show_filmstrip,
                    show_inspector: self.settings.show_inspector,
                    show_editor: self.show_editor,
                    is_fullscreen: self.is_fullscreen,
                    is_dark: self.tokens.is_dark,
                    is_edited: !self.adjustments.is_identity(),
                    metadata,
                    shortcuts: &self.settings.shortcuts,
                },
                &self.tokens,
                &mut cmds,
            );
        }

        if show_chrome && self.settings.show_statusbar {
            let anim_total = self
                .active_image
                .as_ref()
                .map(|i| i.frames.len())
                .unwrap_or(0);
            show_statusbar(
                ctx,
                &StatusBarView {
                    metadata,
                    current_index: self.current_index,
                    total_images: self.filtered_entries.len(),
                    zoom_mode: self.view_state.zoom_mode,
                    zoom_factor: self.view_state.zoom_factor,
                    active_directory: self.active_directory.as_deref(),
                    is_loading: self.is_loading,
                    is_slideshow: self.is_slideshow,
                    anim_frame: self.anim_frame_index,
                    anim_total,
                    cache_mb: self.cache.current_bytes() as f32 / (1024.0 * 1024.0),
                },
                &self.tokens,
            );
        }

        let mut thumb_requests = Vec::new();
        if show_chrome && self.settings.show_filmstrip {
            show_filmstrip(
                ctx,
                &mut FilmstripView {
                    entries: &self.filtered_entries,
                    current_index: self.current_index,
                    thumb_size: self.settings.thumbnail_size,
                    favorites: &self.favorites_set,
                    active_directory: self.active_directory.as_deref(),
                    filter: &mut self.filter,
                    search_focus_requested: &mut self.search_focus_requested,
                    folder_browser_open: &mut self.folder_browser_open,
                    textures: &self.thumb_textures,
                    scroll_to_active: &mut self.scroll_to_active,
                },
                &self.tokens,
                &mut cmds,
                &mut thumb_requests,
            );
        }
        for path in thumb_requests {
            self.thumbnails.request(&path);
        }

        if show_chrome && self.settings.show_inspector {
            show_inspector(ctx, metadata, is_fav, &self.tokens, &mut cmds);
        } else if show_chrome && self.show_editor && has_image {
            show_editor_panel(
                ctx,
                &mut self.adjustments,
                self.crop_mode,
                &mut self.export_format,
                &mut self.jpeg_quality,
                &self.tokens,
                &mut cmds,
            );
        }

        // Main central canvas
        let active_dims = self
            .active_image
            .as_ref()
            .map(|i| (i.metadata.width, i.metadata.height));
        let has_alpha = self
            .active_image
            .as_ref()
            .map(|i| i.metadata.has_alpha)
            .unwrap_or(false);
        show_canvas(
            ctx,
            &mut CanvasView {
                texture: self.active_texture.as_ref(),
                has_alpha,
                view_state: &mut self.view_state,
                canvas_background: self.settings.canvas_background,
                is_loading: self.is_loading,
                error_message: self.active_error.as_deref(),
                current_path: cur_path.as_ref(),
                is_favorite: is_fav,
                recent_files: &self.settings.recent_files,
                wheel_navigates: self.settings.wheel_navigates,
                crop_mode: self.crop_mode,
                crop_rect: &mut self.adjustments.crop,
                crop_aspect: self.crop_aspect,
                drag_hovering,
                shortcuts: &self.settings.shortcuts,
                active_image_dims: active_dims,
            },
            &self.tokens,
            &mut cmds,
        );

        // If search query changed, refilter immediately
        if self.filter.search_query != prev_query {
            self.rebuild_filtered();
        }

        // Modals
        let outcome = show_modals(
            ctx,
            &mut self.modals,
            &mut self.settings,
            cur_file_name.as_deref(),
            &self.tokens,
            &mut cmds,
        );
        if outcome.settings_dirty {
            self.mark_settings_dirty();
        }
        if let Some(new_name) = outcome.confirm_rename {
            self.execute_rename(&new_name);
        }
        if outcome.confirm_delete {
            self.execute_delete();
        }

        // Toast notifications
        let bottom_offset = if show_chrome && self.settings.show_statusbar {
            24.0
        } else {
            0.0
        } + if show_chrome && self.settings.show_filmstrip {
            (self.settings.thumbnail_size + 62.0).clamp(112.0, 224.0)
        } else {
            0.0
        };
        show_notifications(ctx, &mut self.notifications, bottom_offset, &self.tokens);

        // Execute queued commands
        self.handle_commands(ctx, cmds);
        self.persist_window_geometry(ctx);

        // Keep UI responsive during background loading
        if self.is_loading {
            ctx.request_repaint_after(Duration::from_millis(50));
        }

        // Optional built-in framebuffer screenshot capture (`--screenshot <path>`)
        if let Some(ref out_path) = self.screenshot_path.clone() {
            // Check if a screenshot event arrived
            let mut captured: Option<std::sync::Arc<egui::ColorImage>> = None;
            ctx.input(|i| {
                for ev in &i.events {
                    if let egui::Event::Screenshot { image, .. } = ev {
                        captured = Some(image.clone());
                    }
                }
            });
            if let Some(img) = captured {
                let w = img.width() as u32;
                let h = img.height() as u32;
                let mut raw = Vec::with_capacity((w * h * 4) as usize);
                for px in &img.pixels {
                    raw.extend_from_slice(&px.to_array());
                }
                if let Some(rgba) = image::RgbaImage::from_raw(w, h, raw) {
                    if let Some(parent) = out_path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    let _ = rgba.save(out_path);
                }
                self.screenshot_done = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else if !self.screenshot_requested && !self.screenshot_done {
                let has_content = self.active_texture.is_some() || self.active_error.is_some();
                let thumbs_ready = self.is_fullscreen
                    || !self.settings.show_filmstrip
                    || self.filtered_entries.is_empty()
                    || self.thumb_textures.len() >= self.filtered_entries.len().min(6);
                if has_content && thumbs_ready && self.view_state.fade_alpha >= 0.99 {
                    self.screenshot_ready_frames += 1;
                    if self.screenshot_ready_frames >= 6 {
                        self.screenshot_requested = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                            egui::UserData::default(),
                        ));
                    }
                }
                ctx.request_repaint_after(Duration::from_millis(80));
            } else {
                ctx.request_repaint_after(Duration::from_millis(80));
            }
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.screenshot_path.is_some() {
            return;
        }
        if let Err(e) = self.settings.save() {
            log::warn!("Failed to persist settings on exit: {}", e);
        }
    }
}
