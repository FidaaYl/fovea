use std::cmp::Ordering;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::core::formats::{extension_lower, extension_matches_filter, is_image_path};
use crate::models::{FilterState, ImageEntry, SortDirection, SortOrder};

/// Fast non-recursive directory scan returning lightweight `ImageEntry` metadata.
/// Does not decode image contents, so directories with thousands of images scan in milliseconds.
pub fn scan_directory(dir: &Path) -> Vec<ImageEntry> {
    let mut entries = Vec::new();
    let read_dir = match fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(e) => {
            log::warn!("Cannot read directory '{}': {}", dir.display(), e);
            return entries;
        }
    };

    for item in read_dir.flatten() {
        let path = item.path();
        if !is_image_path(&path) {
            continue;
        }
        let meta = match item.metadata() {
            Ok(m) if m.is_file() => m,
            _ => continue,
        };
        entries.push(entry_from_meta(path, meta));
    }

    entries
}

/// Build `ImageEntry` records from an explicit list of paths (e.g., Favorites or Recent files).
pub fn entries_from_paths(paths: &[PathBuf]) -> Vec<ImageEntry> {
    let mut out = Vec::with_capacity(paths.len());
    for path in paths {
        if let Ok(meta) = fs::metadata(path)
            && meta.is_file()
        {
            out.push(entry_from_meta(path.clone(), meta));
        }
    }
    out
}

fn entry_from_meta(path: PathBuf, meta: fs::Metadata) -> ImageEntry {
    let file_name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let file_name_lower = file_name.to_ascii_lowercase();
    let extension = extension_lower(&path);
    ImageEntry {
        path,
        file_name,
        file_name_lower,
        extension,
        file_size: meta.len(),
        modified: meta.modified().ok(),
    }
}

/// Apply search query, format filter, favorites filter, and sorting to an entry list.
pub fn filter_and_sort(
    entries: &[ImageEntry],
    filter: &FilterState,
    favorites: &HashSet<PathBuf>,
) -> Vec<ImageEntry> {
    let query = filter.search_query.trim().to_ascii_lowercase();
    let format_filter = filter.format_filter.as_deref().unwrap_or("");

    let mut result: Vec<ImageEntry> = entries
        .iter()
        .filter(|e| {
            if !query.is_empty() && !e.file_name_lower.contains(&query) {
                return false;
            }
            if !extension_matches_filter(&e.extension, format_filter) {
                return false;
            }
            if filter.favorites_only && !favorites.contains(&e.path) {
                return false;
            }
            true
        })
        .cloned()
        .collect();

    sort_entries(&mut result, filter.sort_order, filter.sort_direction);
    result
}

/// Sort `ImageEntry` slice in-place according to chosen order and direction.
pub fn sort_entries(entries: &mut [ImageEntry], order: SortOrder, direction: SortDirection) {
    entries.sort_by(|a, b| {
        let ord = match order {
            SortOrder::Name => natural_cmp(&a.file_name_lower, &b.file_name_lower),
            SortOrder::Date => a
                .modified
                .cmp(&b.modified)
                .then_with(|| natural_cmp(&a.file_name_lower, &b.file_name_lower)),
            SortOrder::Size => a
                .file_size
                .cmp(&b.file_size)
                .then_with(|| natural_cmp(&a.file_name_lower, &b.file_name_lower)),
            SortOrder::Type => a
                .extension
                .cmp(&b.extension)
                .then_with(|| natural_cmp(&a.file_name_lower, &b.file_name_lower)),
        };
        match direction {
            SortDirection::Ascending => ord,
            SortDirection::Descending => ord.reverse(),
        }
    });
}

/// Zero-dependency natural alphanumeric comparator so `photo2.jpg` precedes `photo10.jpg`.
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let mut ai = a.bytes().peekable();
    let mut bi = b.bytes().peekable();

    while let (Some(&ac), Some(&bc)) = (ai.peek(), bi.peek()) {
        if ac.is_ascii_digit() && bc.is_ascii_digit() {
            let mut a_num = Vec::new();
            while let Some(&d) = ai.peek() {
                if d.is_ascii_digit() {
                    a_num.push(d);
                    ai.next();
                } else {
                    break;
                }
            }
            let mut b_num = Vec::new();
            while let Some(&d) = bi.peek() {
                if d.is_ascii_digit() {
                    b_num.push(d);
                    bi.next();
                } else {
                    break;
                }
            }

            let a_trim = trim_leading_zeros(&a_num);
            let b_trim = trim_leading_zeros(&b_num);
            let ord = a_trim
                .len()
                .cmp(&b_trim.len())
                .then_with(|| a_trim.cmp(b_trim));
            if ord != Ordering::Equal {
                return ord;
            }
            // Tie-break by original digit length so "01" and "1" have deterministic order.
            let len_ord = a_num.len().cmp(&b_num.len());
            if len_ord != Ordering::Equal {
                return len_ord;
            }
        } else {
            let ord = ac.cmp(&bc);
            if ord != Ordering::Equal {
                return ord;
            }
            ai.next();
            bi.next();
        }
    }

    ai.len().cmp(&bi.len())
}

fn trim_leading_zeros(digits: &[u8]) -> &[u8] {
    let first_nonzero = digits
        .iter()
        .position(|&b| b != b'0')
        .unwrap_or(digits.len());
    &digits[first_nonzero..]
}

/// List immediate child subdirectories (used in the collapsible folder browser).
pub fn list_subdirectories(dir: &Path) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let rd = match fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(_) => return dirs,
    };
    for item in rd.flatten() {
        let p = item.path();
        if p.is_dir()
            && let Some(name) = p.file_name().and_then(|n| n.to_str())
            && !name.starts_with('.')
        {
            dirs.push(p);
        }
    }
    dirs.sort_by(|a, b| {
        let an = a
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_ascii_lowercase();
        let bn = b
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_ascii_lowercase();
        natural_cmp(&an, &bn)
    });
    dirs
}
