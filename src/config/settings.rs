use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::config::ShortcutMap;
use crate::error::{FoveaError, FoveaResult};
use crate::models::{CanvasBackground, SortDirection, SortOrder, ThemeMode};

pub const MAX_RECENT_FILES: usize = 40;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct WindowGeometry {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub maximized: bool,
}

impl Default for WindowGeometry {
    fn default() -> Self {
        Self {
            x: 120.0,
            y: 80.0,
            width: 1280.0,
            height: 800.0,
            maximized: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: ThemeMode,
    pub canvas_background: CanvasBackground,
    pub show_filmstrip: bool,
    pub show_inspector: bool,
    pub show_toolbar: bool,
    pub show_statusbar: bool,
    pub thumbnail_size: f32,
    pub wheel_navigates: bool,
    pub slideshow_interval_secs: f32,
    pub slideshow_loop: bool,
    pub slideshow_shuffle: bool,
    pub smooth_transitions: bool,
    pub smooth_scaling: bool,
    pub confirm_delete: bool,
    pub use_recycle_bin: bool,
    pub sort_order: SortOrder,
    pub sort_direction: SortDirection,
    pub last_directory: Option<PathBuf>,
    pub window: WindowGeometry,
    pub recent_files: Vec<PathBuf>,
    pub favorites: Vec<PathBuf>,
    pub pinned_folders: Vec<PathBuf>,
    pub memory_cache_mb: usize,
    pub shortcuts: ShortcutMap,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Dark,
            canvas_background: CanvasBackground::Checkerboard,
            show_filmstrip: true,
            show_inspector: false,
            show_toolbar: true,
            show_statusbar: true,
            thumbnail_size: 84.0,
            wheel_navigates: false,
            slideshow_interval_secs: 3.5,
            slideshow_loop: true,
            slideshow_shuffle: false,
            smooth_transitions: true,
            smooth_scaling: true,
            confirm_delete: true,
            use_recycle_bin: true,
            sort_order: SortOrder::Name,
            sort_direction: SortDirection::Ascending,
            last_directory: None,
            window: WindowGeometry::default(),
            recent_files: Vec::new(),
            favorites: Vec::new(),
            pinned_folders: Vec::new(),
            memory_cache_mb: 256,
            shortcuts: ShortcutMap::default(),
        }
    }
}

impl Settings {
    pub fn config_dir() -> Option<PathBuf> {
        dirs::config_dir().map(|d| d.join("Fovea"))
    }

    pub fn cache_dir() -> Option<PathBuf> {
        dirs::cache_dir().map(|d| d.join("Fovea").join("thumbnails"))
    }

    pub fn config_path() -> Option<PathBuf> {
        Self::config_dir().map(|d| d.join("settings.json"))
    }

    pub fn load() -> Self {
        match Self::config_path() {
            Some(path) if path.exists() => Self::load_from(&path).unwrap_or_else(|e| {
                log::warn!("Failed to load settings from {}: {}", path.display(), e);
                Self::default()
            }),
            _ => Self::default(),
        }
    }

    pub fn load_from(path: &Path) -> FoveaResult<Self> {
        let raw = fs::read_to_string(path).map_err(|source| FoveaError::Io {
            path: Some(path.to_path_buf()),
            source,
        })?;
        let mut settings: Self =
            serde_json::from_str(&raw).map_err(|e| FoveaError::Config(e.to_string()))?;
        settings.shortcuts.ensure_defaults();
        settings.thumbnail_size = settings.thumbnail_size.clamp(48.0, 160.0);
        settings.slideshow_interval_secs = settings.slideshow_interval_secs.clamp(0.5, 60.0);
        settings.memory_cache_mb = settings.memory_cache_mb.clamp(64, 2048);
        Ok(settings)
    }

    pub fn save(&self) -> FoveaResult<()> {
        let path = Self::config_path()
            .ok_or_else(|| FoveaError::Config("Could not determine config directory".into()))?;
        self.save_to(&path)
    }

    pub fn save_to(&self, path: &Path) -> FoveaResult<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|source| FoveaError::Io {
                path: Some(parent.to_path_buf()),
                source,
            })?;
        }
        let json =
            serde_json::to_string_pretty(self).map_err(|e| FoveaError::Config(e.to_string()))?;
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, json).map_err(|source| FoveaError::Io {
            path: Some(tmp.clone()),
            source,
        })?;
        fs::rename(&tmp, path).map_err(|source| FoveaError::Io {
            path: Some(path.to_path_buf()),
            source,
        })?;
        Ok(())
    }

    pub fn add_recent(&mut self, path: &Path) {
        let canonical = normalize_path(path);
        self.recent_files.retain(|p| p != &canonical);
        self.recent_files.insert(0, canonical);
        self.recent_files.truncate(MAX_RECENT_FILES);
    }

    pub fn is_favorite(&self, path: &Path) -> bool {
        let canonical = normalize_path(path);
        self.favorites.iter().any(|p| p == &canonical)
    }

    pub fn toggle_favorite(&mut self, path: &Path) -> bool {
        let canonical = normalize_path(path);
        if let Some(idx) = self.favorites.iter().position(|p| p == &canonical) {
            self.favorites.remove(idx);
            false
        } else {
            self.favorites.push(canonical);
            true
        }
    }

    pub fn update_path_references(&mut self, old_path: &Path, new_path: Option<&Path>) {
        let old = normalize_path(old_path);
        if let Some(new_p) = new_path {
            let new_norm = normalize_path(new_p);
            for item in &mut self.recent_files {
                if *item == old {
                    *item = new_norm.clone();
                }
            }
            for item in &mut self.favorites {
                if *item == old {
                    *item = new_norm.clone();
                }
            }
        } else {
            self.recent_files.retain(|p| *p != old);
            self.favorites.retain(|p| *p != old);
        }
        // Deduplicate recents preserving order
        let mut seen = HashSet::new();
        self.recent_files.retain(|p| seen.insert(p.clone()));
    }
}

fn normalize_path(path: &Path) -> PathBuf {
    path.to_path_buf()
}
