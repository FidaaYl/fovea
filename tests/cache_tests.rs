use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use fovea::core::cache::{ImageCache, preload_neighbors};
use fovea::models::{DecodedImage, ExifInfo, ImageMetadata, RgbaFrame};

fn dummy_image(name: &str, byte_mb: usize) -> DecodedImage {
    let byte_len = byte_mb * 1024 * 1024;
    let pixels = vec![0u8; byte_len];
    let path = PathBuf::from(format!("/fake/{}.png", name));
    DecodedImage {
        path: path.clone(),
        frames: vec![RgbaFrame {
            width: 1,
            height: (byte_len / 4) as u32,
            pixels: Arc::new(pixels),
            delay: Duration::from_millis(100),
        }],
        metadata: ImageMetadata {
            path,
            file_name: format!("{}.png", name),
            extension: "png".to_string(),
            format_name: "PNG".to_string(),
            file_size: byte_len as u64,
            width: 1,
            height: (byte_len / 4) as u32,
            original_width: 1,
            original_height: (byte_len / 4) as u32,
            color_depth: Some("32-bit RGBA".to_string()),
            has_alpha: false,
            is_animated: false,
            frame_count: 1,
            is_downsampled: false,
            modified: None,
            exif: ExifInfo::default(),
            decode_time_ms: 1.0,
        },
    }
}

#[test]
fn lru_evicts_oldest_when_over_budget() {
    let mut cache = ImageCache::new(32);
    // Insert 3 x 12 MB = 36 MB -> oldest (a) should be evicted
    cache.insert(dummy_image("a", 12), None);
    cache.insert(dummy_image("b", 12), None);
    cache.insert(dummy_image("c", 12), None);

    assert!(!cache.contains(&PathBuf::from("/fake/a.png")));
    assert!(cache.contains(&PathBuf::from("/fake/b.png")));
    assert!(cache.contains(&PathBuf::from("/fake/c.png")));
    assert!(cache.current_bytes() <= cache.max_bytes());
}

#[test]
fn pinned_entry_is_protected_from_eviction() {
    let mut cache = ImageCache::new(32);
    let pinned = PathBuf::from("/fake/a.png");
    cache.insert(dummy_image("a", 12), Some(&pinned));
    cache.insert(dummy_image("b", 12), Some(&pinned));
    cache.insert(dummy_image("c", 12), Some(&pinned));

    assert!(cache.contains(&pinned));
    assert!(!cache.contains(&PathBuf::from("/fake/b.png")));
    assert!(cache.contains(&PathBuf::from("/fake/c.png")));
}

#[test]
fn rename_updates_cache_key_and_metadata() {
    let mut cache = ImageCache::new(32);
    let old = PathBuf::from("/fake/old.png");
    let new = PathBuf::from("/fake/new.png");
    cache.insert(dummy_image("old", 4), None);
    cache.rename(&old, &new);

    assert!(!cache.contains(&old));
    let fetched = cache.get(&new).expect("renamed image must exist");
    assert_eq!(fetched.path, new);
    assert_eq!(fetched.metadata.file_name, "new.png");
}

#[test]
fn preload_neighbors_wraps_around() {
    assert_eq!(preload_neighbors(10, 0, 2), vec![1, 9, 2, 8]);
    assert_eq!(preload_neighbors(1, 0, 2), Vec::<usize>::new());
    assert_eq!(preload_neighbors(0, 0, 2), Vec::<usize>::new());
    assert_eq!(preload_neighbors(3, 1, 2), vec![2, 0]);
}
