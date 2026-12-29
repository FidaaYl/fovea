use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::UNIX_EPOCH;

use crossbeam_channel::{Receiver, Sender, bounded};
use image::{ColorType, ImageEncoder};

use crate::config::Settings;
use crate::core::decoder::decode_thumbnail;

/// Pixel size used for generated thumbnails (crisp even on HiDPI filmstrips).
pub const THUMBNAIL_PIXEL_SIZE: u32 = 192;
/// Maximum number of thumbnails kept in GPU/CPU memory cache simultaneously.
pub const MAX_MEMORY_THUMBNAILS: usize = 600;
/// Maximum concurrent thumbnail generation jobs queued.
const MAX_QUEUE_CAPACITY: usize = 256;

#[derive(Debug)]
pub struct ThumbnailResult {
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// Manages background thumbnail generation plus persistent disk caching.
pub struct ThumbnailManager {
    tx: Sender<PathBuf>,
    rx: Receiver<Option<ThumbnailResult>>,
    in_flight: HashSet<PathBuf>,
    failed: HashSet<PathBuf>,
    order: VecDeque<PathBuf>,
    cache_sizes: HashMap<PathBuf, (u32, u32)>,
    pending_results: Vec<ThumbnailResult>,
}

impl ThumbnailManager {
    pub fn new() -> Self {
        let worker_count = thread::available_parallelism()
            .map(|n| n.get().saturating_sub(1).clamp(1, 4))
            .unwrap_or(2);
        let cache_dir = Settings::cache_dir().map(Arc::new);
        if let Some(ref dir) = cache_dir {
            let _ = fs::create_dir_all(dir.as_ref());
        }

        let (job_tx, job_rx) = bounded::<PathBuf>(MAX_QUEUE_CAPACITY);
        let (res_tx, res_rx) = bounded::<Option<ThumbnailResult>>(MAX_QUEUE_CAPACITY);

        for i in 0..worker_count {
            let rx = job_rx.clone();
            let tx = res_tx.clone();
            let dir = cache_dir.clone();
            let _ = thread::Builder::new()
                .name(format!("fovea-thumb-{}", i))
                .spawn(move || {
                    while let Ok(path) = rx.recv() {
                        let result = load_or_generate(&path, dir.as_deref());
                        let _ = tx.send(result);
                    }
                });
        }

        Self {
            tx: job_tx,
            rx: res_rx,
            in_flight: HashSet::new(),
            failed: HashSet::new(),
            order: VecDeque::new(),
            cache_sizes: HashMap::new(),
            pending_results: Vec::new(),
        }
    }

    /// Queue a thumbnail request if not already loaded, in flight, or known-failed.
    pub fn request(&mut self, path: &Path) {
        if self.cache_sizes.contains_key(path)
            || self.in_flight.contains(path)
            || self.failed.contains(path)
        {
            return;
        }
        if self.tx.try_send(path.to_path_buf()).is_ok() {
            self.in_flight.insert(path.to_path_buf());
        }
    }

    /// Drain newly completed thumbnail bitmaps ready for GPU texture upload.
    pub fn drain_ready(&mut self) -> Vec<ThumbnailResult> {
        while let Ok(opt) = self.rx.try_recv() {
            if let Some(res) = opt {
                self.in_flight.remove(&res.path);
                self.cache_sizes
                    .insert(res.path.clone(), (res.width, res.height));
                self.order.push_back(res.path.clone());
                self.pending_results.push(res);
            }
        }
        // Clear any stale in-flight entries when channel is idle.
        std::mem::take(&mut self.pending_results)
    }

    /// Evict oldest thumbnail records and return paths whose GPU textures should be dropped.
    pub fn evict_excess(&mut self) -> Vec<PathBuf> {
        let mut evicted = Vec::new();
        while self.order.len() > MAX_MEMORY_THUMBNAILS {
            if let Some(oldest) = self.order.pop_front() {
                self.cache_sizes.remove(&oldest);
                evicted.push(oldest);
            }
        }
        evicted
    }

    pub fn forget(&mut self, path: &Path) {
        self.cache_sizes.remove(path);
        self.in_flight.remove(path);
        self.failed.remove(path);
        self.order.retain(|p| p != path);
    }

    pub fn mark_failed(&mut self, path: &Path) {
        self.in_flight.remove(path);
        self.failed.insert(path.to_path_buf());
    }

    pub fn has_loaded(&self, path: &Path) -> bool {
        self.cache_sizes.contains_key(path)
    }

    pub fn clear_failed(&mut self) {
        self.failed.clear();
    }
}

impl Default for ThumbnailManager {
    fn default() -> Self {
        Self::new()
    }
}

fn load_or_generate(path: &Path, cache_dir: Option<&PathBuf>) -> Option<ThumbnailResult> {
    let cache_file = cache_dir.and_then(|dir| disk_cache_path(dir, path));

    if let Some(ref cf) = cache_file
        && cf.exists()
        && let Ok(img) = image::open(cf)
    {
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        return Some(ThumbnailResult {
            path: path.to_path_buf(),
            width: w,
            height: h,
            pixels: rgba.into_raw(),
        });
    }

    let (w, h, pixels) = decode_thumbnail(path, THUMBNAIL_PIXEL_SIZE).ok()?;

    if let Some(ref cf) = cache_file {
        let _ = write_cached_png(cf, w, h, &pixels);
    }

    Some(ThumbnailResult {
        path: path.to_path_buf(),
        width: w,
        height: h,
        pixels,
    })
}

fn write_cached_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> std::io::Result<()> {
    let file = fs::File::create(path)?;
    let writer = std::io::BufWriter::new(file);
    let encoder = image::codecs::png::PngEncoder::new_with_quality(
        writer,
        image::codecs::png::CompressionType::Fast,
        image::codecs::png::FilterType::NoFilter,
    );
    encoder
        .write_image(rgba, width, height, ColorType::Rgba8.into())
        .map_err(std::io::Error::other)
}

/// Stable 64-bit FNV-1a cache key incorporating path, file size, and modification time.
pub fn disk_cache_path(cache_dir: &Path, image_path: &Path) -> Option<PathBuf> {
    let meta = fs::metadata(image_path).ok()?;
    let size = meta.len();
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let feed = |h: &mut u64, bytes: &[u8]| {
        for &b in bytes {
            *h ^= b as u64;
            *h = h.wrapping_mul(0x0100_0000_01b3);
        }
    };
    feed(&mut hash, image_path.to_string_lossy().as_bytes());
    feed(&mut hash, &size.to_le_bytes());
    feed(&mut hash, &mtime.to_le_bytes());
    feed(&mut hash, &THUMBNAIL_PIXEL_SIZE.to_le_bytes());

    Some(cache_dir.join(format!("{:016x}.png", hash)))
}
