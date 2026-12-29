use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};

use crate::models::DecodedImage;

/// Byte-budgeted LRU cache for decoded full-resolution images.
/// Guarantees bounded memory consumption even when browsing folders with thousands of photos.
pub struct ImageCache {
    max_bytes: usize,
    current_bytes: usize,
    entries: HashMap<PathBuf, CacheEntry>,
    order: VecDeque<PathBuf>,
}

struct CacheEntry {
    image: DecodedImage,
    bytes: usize,
}

impl ImageCache {
    pub fn new(max_mb: usize) -> Self {
        Self {
            max_bytes: max_mb.max(32) * 1024 * 1024,
            current_bytes: 0,
            entries: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    pub fn set_budget_mb(&mut self, max_mb: usize) {
        self.max_bytes = max_mb.max(32) * 1024 * 1024;
        self.evict_if_needed(None);
    }

    pub fn max_bytes(&self) -> usize {
        self.max_bytes
    }

    pub fn current_bytes(&self) -> usize {
        self.current_bytes
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn contains(&self, path: &Path) -> bool {
        self.entries.contains_key(path)
    }

    /// Retrieve a cached image and promote it to most-recently-used.
    pub fn get(&mut self, path: &Path) -> Option<DecodedImage> {
        let found = self.entries.get(path)?.image.clone();
        self.touch(path);
        Some(found)
    }

    /// Insert a decoded image, evicting oldest entries until within budget.
    /// `pinned` prevents evicting the currently visible image when memory is tight.
    pub fn insert(&mut self, image: DecodedImage, pinned: Option<&Path>) {
        let path = image.path.clone();
        let bytes = image.byte_size();

        if let Some(old) = self.entries.remove(&path) {
            self.current_bytes = self.current_bytes.saturating_sub(old.bytes);
            self.order.retain(|p| p != &path);
        }

        // Single huge image larger than cache budget still stays available if pinned.
        if bytes > self.max_bytes && pinned != Some(path.as_path()) {
            return;
        }

        self.current_bytes = self.current_bytes.saturating_add(bytes);
        self.entries
            .insert(path.clone(), CacheEntry { image, bytes });
        self.order.push_back(path);
        self.evict_if_needed(pinned);
    }

    pub fn remove(&mut self, path: &Path) {
        if let Some(removed) = self.entries.remove(path) {
            self.current_bytes = self.current_bytes.saturating_sub(removed.bytes);
            self.order.retain(|p| p != path);
        }
    }

    pub fn rename(&mut self, old_path: &Path, new_path: &Path) {
        if let Some(mut entry) = self.entries.remove(old_path) {
            entry.image.path = new_path.to_path_buf();
            entry.image.metadata.path = new_path.to_path_buf();
            if let Some(name) = new_path
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
            {
                entry.image.metadata.file_name = name;
            }
            self.entries.insert(new_path.to_path_buf(), entry);
            for p in &mut self.order {
                if p == old_path {
                    *p = new_path.to_path_buf();
                }
            }
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.order.clear();
        self.current_bytes = 0;
    }

    fn touch(&mut self, path: &Path) {
        if let Some(pos) = self.order.iter().position(|p| p == path)
            && let Some(key) = self.order.remove(pos)
        {
            self.order.push_back(key);
        }
    }

    fn evict_if_needed(&mut self, pinned: Option<&Path>) {
        let mut attempts = 0;
        let max_attempts = self.order.len();
        while self.current_bytes > self.max_bytes && attempts < max_attempts {
            attempts += 1;
            let Some(oldest) = self.order.pop_front() else {
                break;
            };
            if pinned == Some(oldest.as_path()) {
                self.order.push_back(oldest);
                continue;
            }
            if let Some(removed) = self.entries.remove(&oldest) {
                self.current_bytes = self.current_bytes.saturating_sub(removed.bytes);
            }
        }
    }
}

/// Compute adjacent preload targets around `current_index` (next, prev, +2, -2).
pub fn preload_neighbors(total: usize, current_index: usize, radius: usize) -> Vec<usize> {
    if total <= 1 {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(radius * 2);
    for step in 1..=radius {
        let next = (current_index + step) % total;
        if next != current_index && !out.contains(&next) {
            out.push(next);
        }
        let prev = (current_index + total - (step % total)) % total;
        if prev != current_index && !out.contains(&prev) {
            out.push(prev);
        }
    }
    out
}
