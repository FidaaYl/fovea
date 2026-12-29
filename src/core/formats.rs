use std::path::Path;

/// Recognized image file extensions supported for viewing.
pub const SUPPORTED_EXTENSIONS: &[&str] = &[
    "jpg", "jpeg", "jpe", "jfif", "png", "webp", "gif", "bmp", "dib", "tif", "tiff", "ico", "svg",
    "svgz", "qoi", "tga", "hdr", "ppm", "pgm", "pbm", "pnm", "dds", "ff",
];

/// Extensions recognized as modern container formats that may require optional OS codecs.
pub const OPTIONAL_CODEC_EXTENSIONS: &[&str] = &["avif", "heic", "heif"];

/// Formats supported for exporting / Save As.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Png,
    Jpeg,
    WebP,
    Bmp,
    Tiff,
    Gif,
    Ico,
}

impl ExportFormat {
    pub fn label(self) -> &'static str {
        match self {
            Self::Png => "PNG",
            Self::Jpeg => "JPEG",
            Self::WebP => "WebP",
            Self::Bmp => "BMP",
            Self::Tiff => "TIFF",
            Self::Gif => "GIF",
            Self::Ico => "ICO",
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::WebP => "webp",
            Self::Bmp => "bmp",
            Self::Tiff => "tiff",
            Self::Gif => "gif",
            Self::Ico => "ico",
        }
    }

    pub fn all() -> &'static [ExportFormat] {
        &[
            Self::Png,
            Self::Jpeg,
            Self::WebP,
            Self::Bmp,
            Self::Tiff,
            Self::Gif,
            Self::Ico,
        ]
    }

    pub fn from_path(path: &Path) -> Option<Self> {
        let ext = path.extension()?.to_string_lossy().to_ascii_lowercase();
        match ext.as_str() {
            "png" => Some(Self::Png),
            "jpg" | "jpeg" | "jpe" => Some(Self::Jpeg),
            "webp" => Some(Self::WebP),
            "bmp" => Some(Self::Bmp),
            "tif" | "tiff" => Some(Self::Tiff),
            "gif" => Some(Self::Gif),
            "ico" => Some(Self::Ico),
            _ => None,
        }
    }
}

/// Extract lowercase file extension without leading dot.
pub fn extension_lower(path: &Path) -> String {
    path.extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default()
}

/// Returns true if the path has an extension Fovea can decode natively.
pub fn is_supported_extension(ext: &str) -> bool {
    let lower = ext.to_ascii_lowercase();
    SUPPORTED_EXTENSIONS.contains(&lower.as_str())
}

/// Returns true if the path has a supported extension or optional codec extension.
pub fn is_image_path(path: &Path) -> bool {
    let ext = extension_lower(path);
    is_supported_extension(&ext) || OPTIONAL_CODEC_EXTENSIONS.contains(&ext.as_str())
}

pub fn is_svg_path(path: &Path) -> bool {
    matches!(extension_lower(path).as_str(), "svg" | "svgz")
}

pub fn is_optional_codec_extension(ext: &str) -> bool {
    OPTIONAL_CODEC_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str())
}

/// Human-friendly format label from extension.
pub fn format_display_name(ext: &str) -> &'static str {
    match ext.to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" | "jpe" | "jfif" => "JPEG",
        "png" => "PNG",
        "webp" => "WebP",
        "gif" => "GIF",
        "bmp" | "dib" => "BMP",
        "tif" | "tiff" => "TIFF",
        "ico" => "ICO",
        "svg" | "svgz" => "SVG",
        "avif" => "AVIF",
        "heic" | "heif" => "HEIC/HEIF",
        "qoi" => "QOI",
        "tga" => "TGA",
        "hdr" => "HDR",
        "ppm" | "pgm" | "pbm" | "pnm" => "PNM",
        "dds" => "DDS",
        "ff" => "Farbfeld",
        _ => "Unknown",
    }
}

/// Filter presets exposed in the library bar.
pub fn filter_format_options() -> &'static [(&'static str, &'static str)] {
    &[
        ("All", ""),
        ("JPEG", "jpg"),
        ("PNG", "png"),
        ("WebP", "webp"),
        ("GIF", "gif"),
        ("SVG", "svg"),
        ("TIFF", "tiff"),
        ("BMP", "bmp"),
        ("ICO", "ico"),
    ]
}

/// Checks whether a file extension matches a normalized filter key (handles jpg/jpeg, tif/tiff).
pub fn extension_matches_filter(ext: &str, filter: &str) -> bool {
    if filter.is_empty() {
        return true;
    }
    let e = ext.to_ascii_lowercase();
    match filter {
        "jpg" => matches!(e.as_str(), "jpg" | "jpeg" | "jpe" | "jfif"),
        "tiff" => matches!(e.as_str(), "tif" | "tiff"),
        "svg" => matches!(e.as_str(), "svg" | "svgz"),
        other => e == other,
    }
}

/// Human-readable file size formatter (binary units).
pub fn format_file_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if bytes < 1024 {
        format!("{} B", bytes)
    } else if b < MB {
        format!("{:.1} KB", b / KB)
    } else if b < GB {
        format!("{:.2} MB", b / MB)
    } else {
        format!("{:.2} GB", b / GB)
    }
}
