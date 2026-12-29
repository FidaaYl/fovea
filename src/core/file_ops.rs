use std::borrow::Cow;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use arboard::{Clipboard, ImageData};

use crate::error::{FoveaError, FoveaResult};

/// Validate a filename for Windows/cross-platform safety before renaming.
pub fn validate_filename(name: &str) -> FoveaResult<()> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
        return Err(FoveaError::InvalidName(name.to_string()));
    }
    const FORBIDDEN: &[char] = &['<', '>', ':', '"', '/', '\\', '|', '?', '*'];
    if trimmed
        .chars()
        .any(|c| FORBIDDEN.contains(&c) || c.is_control())
    {
        return Err(FoveaError::InvalidName(name.to_string()));
    }
    if name.ends_with('.') || name.ends_with(' ') || trimmed.ends_with('.') {
        return Err(FoveaError::InvalidName(name.to_string()));
    }
    Ok(())
}

/// Rename a file within its parent directory without overwriting an existing file.
pub fn rename_file(src: &Path, new_name: &str) -> FoveaResult<PathBuf> {
    validate_filename(new_name)?;
    let parent = src
        .parent()
        .ok_or_else(|| FoveaError::InvalidName("No parent directory".into()))?;
    let dest = parent.join(new_name.trim());
    if dest == src {
        return Ok(dest);
    }
    if dest.exists() {
        return Err(FoveaError::FileExists(dest));
    }
    fs::rename(src, &dest).map_err(|source| FoveaError::Io {
        path: Some(dest.clone()),
        source,
    })?;
    Ok(dest)
}

/// Copy an image file into `dest_dir`, preventing accidental overwrites.
pub fn copy_file_to_dir(src: &Path, dest_dir: &Path) -> FoveaResult<PathBuf> {
    let file_name = src
        .file_name()
        .ok_or_else(|| FoveaError::InvalidName("Missing source file name".into()))?;
    let dest = unique_destination(dest_dir, file_name);
    fs::copy(src, &dest).map_err(|source| FoveaError::Io {
        path: Some(dest.clone()),
        source,
    })?;
    Ok(dest)
}

/// Move an image file into `dest_dir` (handles cross-device moves via copy + remove).
pub fn move_file_to_dir(src: &Path, dest_dir: &Path) -> FoveaResult<PathBuf> {
    let file_name = src
        .file_name()
        .ok_or_else(|| FoveaError::InvalidName("Missing source file name".into()))?;
    let dest = dest_dir.join(file_name);
    if dest == src {
        return Ok(dest);
    }
    if dest.exists() {
        return Err(FoveaError::FileExists(dest));
    }
    match fs::rename(src, &dest) {
        Ok(()) => Ok(dest),
        Err(_) => {
            fs::copy(src, &dest).map_err(|source| FoveaError::Io {
                path: Some(dest.clone()),
                source,
            })?;
            fs::remove_file(src).map_err(|source| FoveaError::Io {
                path: Some(src.to_path_buf()),
                source,
            })?;
            Ok(dest)
        }
    }
}

/// Delete a file, preferring OS Recycle Bin when `use_recycle_bin` is true.
pub fn delete_file(path: &Path, use_recycle_bin: bool) -> FoveaResult<()> {
    if use_recycle_bin {
        trash::delete(path).map_err(|e| FoveaError::Trash(e.to_string()))
    } else {
        fs::remove_file(path).map_err(|source| FoveaError::Io {
            path: Some(path.to_path_buf()),
            source,
        })
    }
}

/// Copy raw RGBA image pixels to the system clipboard.
pub fn copy_image_to_clipboard(width: u32, height: u32, rgba: &[u8]) -> FoveaResult<()> {
    let mut clipboard = Clipboard::new().map_err(|e| FoveaError::Clipboard(e.to_string()))?;
    let image = ImageData {
        width: width as usize,
        height: height as usize,
        bytes: Cow::Borrowed(rgba),
    };
    clipboard
        .set_image(image)
        .map_err(|e| FoveaError::Clipboard(e.to_string()))
}

/// Copy a file path string to the system clipboard.
pub fn copy_path_to_clipboard(path: &Path) -> FoveaResult<()> {
    let mut clipboard = Clipboard::new().map_err(|e| FoveaError::Clipboard(e.to_string()))?;
    clipboard
        .set_text(path.to_string_lossy().to_string())
        .map_err(|e| FoveaError::Clipboard(e.to_string()))
}

/// Open the containing folder in the system file explorer, selecting the file on Windows.
pub fn reveal_in_explorer(path: &Path) -> FoveaResult<()> {
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .arg(format!("/select,{}", path.display()))
            .spawn()
            .map_err(|source| FoveaError::Io {
                path: Some(path.to_path_buf()),
                source,
            })?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg("-R")
            .arg(path)
            .spawn()
            .map_err(|source| FoveaError::Io {
                path: Some(path.to_path_buf()),
                source,
            })?;
        Ok(())
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        if let Some(parent) = path.parent() {
            open::that(parent).map_err(|source| FoveaError::Io {
                path: Some(parent.to_path_buf()),
                source,
            })?;
        }
        Ok(())
    }
}

/// Generate a non-colliding destination filename (`name (1).ext`, `name (2).ext`, ...).
fn unique_destination(dir: &Path, file_name: &std::ffi::OsStr) -> PathBuf {
    let candidate = dir.join(file_name);
    if !candidate.exists() {
        return candidate;
    }
    let stem = Path::new(file_name)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "image".to_string());
    let ext = Path::new(file_name)
        .extension()
        .map(|s| s.to_string_lossy().to_string());

    for n in 1..10_000 {
        let name = match ext {
            Some(ref e) if !e.is_empty() => format!("{} ({}).{}", stem, n, e),
            _ => format!("{} ({})", stem, n),
        };
        let p = dir.join(name);
        if !p.exists() {
            return p;
        }
    }
    candidate
}
