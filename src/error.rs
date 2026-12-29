use std::fmt;
use std::path::PathBuf;

/// Unified error type for Fovea operations.
#[derive(Debug)]
pub enum FoveaError {
    Io {
        path: Option<PathBuf>,
        source: std::io::Error,
    },
    UnsupportedFormat(String),
    Decode {
        path: PathBuf,
        message: String,
    },
    Encode {
        path: PathBuf,
        message: String,
    },
    ImageTooLarge {
        width: u32,
        height: u32,
        max_pixels: u64,
    },
    Clipboard(String),
    FileExists(PathBuf),
    InvalidName(String),
    Trash(String),
    Config(String),
}

impl fmt::Display for FoveaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io {
                path: Some(p),
                source,
            } => {
                write!(f, "I/O error on '{}': {}", p.display(), source)
            }
            Self::Io { path: None, source } => write!(f, "I/O error: {}", source),
            Self::UnsupportedFormat(ext) => write!(f, "Unsupported image format: {}", ext),
            Self::Decode { path, message } => {
                write!(f, "Failed to decode '{}': {}", path.display(), message)
            }
            Self::Encode { path, message } => {
                write!(f, "Failed to encode '{}': {}", path.display(), message)
            }
            Self::ImageTooLarge {
                width,
                height,
                max_pixels,
            } => write!(
                f,
                "Image {}x{} exceeds safety limit of {} megapixels",
                width,
                height,
                max_pixels / 1_000_000
            ),
            Self::Clipboard(msg) => write!(f, "Clipboard error: {}", msg),
            Self::FileExists(path) => write!(f, "File already exists: '{}'", path.display()),
            Self::InvalidName(name) => write!(f, "Invalid filename: '{}'", name),
            Self::Trash(msg) => write!(f, "Recycle bin error: {}", msg),
            Self::Config(msg) => write!(f, "Configuration error: {}", msg),
        }
    }
}

impl std::error::Error for FoveaError {}

impl From<std::io::Error> for FoveaError {
    fn from(source: std::io::Error) -> Self {
        Self::Io { path: None, source }
    }
}

pub type FoveaResult<T> = Result<T, FoveaError>;
