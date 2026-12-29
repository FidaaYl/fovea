use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use serde::{Deserialize, Serialize};

/// Represents a single image file entry discovered during directory scanning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageEntry {
    pub path: PathBuf,
    pub file_name: String,
    pub file_name_lower: String,
    pub extension: String,
    pub file_size: u64,
    pub modified: Option<SystemTime>,
}

/// Optional EXIF / camera metadata extracted from an image file.
#[derive(Debug, Clone, Default)]
pub struct ExifInfo {
    pub camera_make: Option<String>,
    pub camera_model: Option<String>,
    pub lens_model: Option<String>,
    pub date_taken: Option<String>,
    pub focal_length: Option<String>,
    pub aperture: Option<String>,
    pub shutter_speed: Option<String>,
    pub iso: Option<String>,
    pub exposure_bias: Option<String>,
    pub flash: Option<String>,
    pub white_balance: Option<String>,
    pub software: Option<String>,
    pub color_space: Option<String>,
    pub orientation: Option<u32>,
    pub gps_coordinates: Option<String>,
}

impl ExifInfo {
    pub fn is_empty(&self) -> bool {
        self.camera_make.is_none()
            && self.camera_model.is_none()
            && self.lens_model.is_none()
            && self.date_taken.is_none()
            && self.focal_length.is_none()
            && self.aperture.is_none()
            && self.shutter_speed.is_none()
            && self.iso.is_none()
            && self.software.is_none()
            && self.gps_coordinates.is_none()
    }
}

/// Full metadata displayed in the inspector panel and status bar.
#[derive(Debug, Clone)]
pub struct ImageMetadata {
    pub path: PathBuf,
    pub file_name: String,
    pub extension: String,
    pub format_name: String,
    pub file_size: u64,
    pub width: u32,
    pub height: u32,
    pub original_width: u32,
    pub original_height: u32,
    pub color_depth: Option<String>,
    pub has_alpha: bool,
    pub is_animated: bool,
    pub frame_count: usize,
    pub is_downsampled: bool,
    pub modified: Option<SystemTime>,
    pub exif: ExifInfo,
    pub decode_time_ms: f32,
}

impl ImageMetadata {
    pub fn aspect_ratio_label(&self) -> String {
        if self.original_width == 0 || self.original_height == 0 {
            return "—".to_string();
        }
        let g = gcd(self.original_width, self.original_height);
        let rw = self.original_width / g;
        let rh = self.original_height / g;
        if rw <= 64 && rh <= 64 {
            format!("{}:{}", rw, rh)
        } else {
            let ratio = self.original_width as f64 / self.original_height as f64;
            format!("{:.2}:1", ratio)
        }
    }

    pub fn megapixels(&self) -> f64 {
        (self.original_width as f64 * self.original_height as f64) / 1_000_000.0
    }
}

fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a.max(1)
}

/// A single RGBA image frame stored in memory.
#[derive(Debug, Clone)]
pub struct RgbaFrame {
    pub width: u32,
    pub height: u32,
    /// Tightly packed RGBA8 pixel data (len == width * height * 4).
    pub pixels: Arc<Vec<u8>>,
    pub delay: Duration,
}

impl RgbaFrame {
    pub fn byte_size(&self) -> usize {
        self.pixels.len()
    }
}

/// Decoded image payload produced by background decoding workers.
#[derive(Debug, Clone)]
pub struct DecodedImage {
    pub path: PathBuf,
    pub frames: Vec<RgbaFrame>,
    pub metadata: ImageMetadata,
}

impl DecodedImage {
    pub fn primary_frame(&self) -> &RgbaFrame {
        &self.frames[0]
    }

    pub fn byte_size(&self) -> usize {
        self.frames.iter().map(|f| f.byte_size()).sum()
    }
}

/// Normalized crop rectangle in `[0.0, 1.0]` coordinates relative to oriented image.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CropRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Default for CropRect {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            width: 1.0,
            height: 1.0,
        }
    }
}

impl CropRect {
    pub fn is_full(&self) -> bool {
        self.x <= 0.001
            && self.y <= 0.001
            && (self.width - 1.0).abs() <= 0.001
            && (self.height - 1.0).abs() <= 0.001
    }

    pub fn clamped(self) -> Self {
        let min_size = 0.02_f32;
        let x = self.x.clamp(0.0, 1.0 - min_size);
        let y = self.y.clamp(0.0, 1.0 - min_size);
        let width = self.width.clamp(min_size, 1.0 - x);
        let height = self.height.clamp(min_size, 1.0 - y);
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

/// Non-destructive editing state applied to the currently viewed image.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EditAdjustments {
    /// Rotation in multiples of 90 degrees (0, 90, 180, 270).
    pub rotation_deg: u16,
    pub flip_horizontal: bool,
    pub flip_vertical: bool,
    /// Brightness offset in range [-1.0, 1.0].
    pub brightness: f32,
    /// Contrast adjustment in range [-1.0, 1.0] (0.0 = neutral).
    pub contrast: f32,
    /// Saturation adjustment in range [-1.0, 1.0] (0.0 = neutral, -1.0 = grayscale).
    pub saturation: f32,
    pub crop: Option<CropRect>,
}

impl Default for EditAdjustments {
    fn default() -> Self {
        Self {
            rotation_deg: 0,
            flip_horizontal: false,
            flip_vertical: false,
            brightness: 0.0,
            contrast: 0.0,
            saturation: 0.0,
            crop: None,
        }
    }
}

impl EditAdjustments {
    pub fn is_identity(&self) -> bool {
        self.rotation_deg.is_multiple_of(360)
            && !self.flip_horizontal
            && !self.flip_vertical
            && self.brightness.abs() < 0.001
            && self.contrast.abs() < 0.001
            && self.saturation.abs() < 0.001
            && self.crop.map(|c| c.is_full()).unwrap_or(true)
    }

    pub fn has_color_adjustments(&self) -> bool {
        self.brightness.abs() >= 0.001
            || self.contrast.abs() >= 0.001
            || self.saturation.abs() >= 0.001
    }

    pub fn rotate_cw(&mut self) {
        self.rotation_deg = (self.rotation_deg + 90) % 360;
    }

    pub fn rotate_ccw(&mut self) {
        self.rotation_deg = (self.rotation_deg + 270) % 360;
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// How the image fits within the central viewport.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ZoomMode {
    #[default]
    Fit,
    Fill,
    FitWidth,
    FitHeight,
    Actual,
    Custom,
}

/// Background displayed behind images and transparent regions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CanvasBackground {
    #[default]
    Checkerboard,
    Dark,
    MidGray,
    Light,
    Black,
}

impl CanvasBackground {
    pub fn label(self) -> &'static str {
        match self {
            Self::Checkerboard => "Checkerboard",
            Self::Dark => "Charcoal",
            Self::MidGray => "18% Gray",
            Self::Light => "Light",
            Self::Black => "Pure Black",
        }
    }

    pub fn all() -> &'static [CanvasBackground] {
        &[
            Self::Checkerboard,
            Self::Dark,
            Self::MidGray,
            Self::Light,
            Self::Black,
        ]
    }
}

/// Sorting criterion for image lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SortOrder {
    #[default]
    Name,
    Date,
    Size,
    Type,
}

impl SortOrder {
    pub fn label(self) -> &'static str {
        match self {
            Self::Name => "Name",
            Self::Date => "Date",
            Self::Size => "Size",
            Self::Type => "Type",
        }
    }

    pub fn all() -> &'static [SortOrder] {
        &[Self::Name, Self::Date, Self::Size, Self::Type]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SortDirection {
    #[default]
    Ascending,
    Descending,
}

impl SortDirection {
    pub fn toggle(&mut self) {
        *self = match self {
            Self::Ascending => Self::Descending,
            Self::Descending => Self::Ascending,
        };
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Self::Ascending => "↑",
            Self::Descending => "↓",
        }
    }
}

/// Active collection displayed in the filmstrip / browser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BrowseMode {
    #[default]
    Folder,
    Favorites,
    Recent,
}

impl BrowseMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Folder => "Folder",
            Self::Favorites => "Favorites",
            Self::Recent => "Recent",
        }
    }
}

/// Application color theme preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
    System,
}

impl ThemeMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
            Self::System => "System",
        }
    }

    pub fn all() -> &'static [ThemeMode] {
        &[Self::Dark, Self::Light, Self::System]
    }
}

/// Search / filter state for the active image collection.
#[derive(Debug, Clone, Default)]
pub struct FilterState {
    pub search_query: String,
    pub format_filter: Option<String>,
    pub favorites_only: bool,
    pub sort_order: SortOrder,
    pub sort_direction: SortDirection,
    pub browse_mode: BrowseMode,
}

/// Interactive view transform state.
#[derive(Debug, Clone)]
pub struct ViewState {
    pub zoom_mode: ZoomMode,
    pub zoom_factor: f32,
    pub pan_offset: [f32; 2],
    pub show_pixel_grid: bool,
    pub smooth_scaling: bool,
    pub fade_alpha: f32,
}

impl Default for ViewState {
    fn default() -> Self {
        Self {
            zoom_mode: ZoomMode::Fit,
            zoom_factor: 1.0,
            pan_offset: [0.0, 0.0],
            show_pixel_grid: true,
            smooth_scaling: true,
            fade_alpha: 1.0,
        }
    }
}

impl ViewState {
    pub fn reset_view(&mut self) {
        self.zoom_mode = ZoomMode::Fit;
        self.pan_offset = [0.0, 0.0];
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Debug, Clone)]
pub struct AppNotification {
    pub message: String,
    pub kind: ToastKind,
    pub created_at: Instant,
    pub duration: Duration,
}

impl AppNotification {
    pub fn new(message: impl Into<String>, kind: ToastKind) -> Self {
        let duration = match kind {
            ToastKind::Error => Duration::from_secs(5),
            ToastKind::Warning => Duration::from_secs(4),
            _ => Duration::from_secs(2),
        };
        Self {
            message: message.into(),
            kind,
            created_at: Instant::now(),
            duration,
        }
    }

    pub fn is_expired(&self) -> bool {
        self.created_at.elapsed() >= self.duration
    }
}
