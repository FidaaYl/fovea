use std::cmp::Ordering;
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

use fovea::core::scanner::{filter_and_sort, natural_cmp, scan_directory, sort_entries};
use fovea::models::{FilterState, ImageEntry, SortDirection, SortOrder};
use tempfile::tempdir;

fn make_entry(name: &str, ext: &str, size: u64) -> ImageEntry {
    ImageEntry {
        path: PathBuf::from(format!("/tmp/{}", name)),
        file_name: name.to_string(),
        file_name_lower: name.to_ascii_lowercase(),
        extension: ext.to_string(),
        file_size: size,
        modified: None,
    }
}

#[test]
fn natural_sort_orders_numbers_numerically() {
    assert_eq!(natural_cmp("img2.png", "img10.png"), Ordering::Less);
    assert_eq!(natural_cmp("frame_001.jpg", "frame_2.jpg"), Ordering::Less);
    assert_eq!(natural_cmp("a10b2", "a2b10"), Ordering::Greater);
    assert_eq!(natural_cmp("same.png", "same.png"), Ordering::Equal);
}

#[test]
fn sort_entries_respects_order_and_direction() {
    let mut entries = vec![
        make_entry("photo10.jpg", "jpg", 300),
        make_entry("alpha.png", "png", 100),
        make_entry("photo2.webp", "webp", 200),
    ];

    sort_entries(&mut entries, SortOrder::Name, SortDirection::Ascending);
    let names: Vec<_> = entries.iter().map(|e| e.file_name.as_str()).collect();
    assert_eq!(names, vec!["alpha.png", "photo2.webp", "photo10.jpg"]);

    sort_entries(&mut entries, SortOrder::Size, SortDirection::Descending);
    let sizes: Vec<_> = entries.iter().map(|e| e.file_size).collect();
    assert_eq!(sizes, vec![300, 200, 100]);

    sort_entries(&mut entries, SortOrder::Type, SortDirection::Ascending);
    let exts: Vec<_> = entries.iter().map(|e| e.extension.as_str()).collect();
    assert_eq!(exts, vec!["jpg", "png", "webp"]);
}

#[test]
fn filter_and_sort_handles_query_format_and_favorites() {
    let entries = vec![
        make_entry("sunset_1.jpg", "jpg", 500),
        make_entry("sunset_2.png", "png", 700),
        make_entry("portrait.jpeg", "jpeg", 400),
    ];
    let mut favs = HashSet::new();
    favs.insert(PathBuf::from("/tmp/sunset_1.jpg"));

    let filter = FilterState {
        search_query: "SUNSET".to_string(),
        format_filter: Some("jpg".to_string()),
        favorites_only: true,
        sort_order: SortOrder::Name,
        sort_direction: SortDirection::Ascending,
        ..Default::default()
    };

    let filtered = filter_and_sort(&entries, &filter, &favs);
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].file_name, "sunset_1.jpg");
}

#[test]
fn scan_directory_ignores_non_images_and_subfolders() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("a.png"), b"123").unwrap();
    fs::write(dir.path().join("b.jpg"), b"1234").unwrap();
    fs::write(dir.path().join("notes.txt"), b"hello").unwrap();
    fs::create_dir(dir.path().join("subdir")).unwrap();

    let found = scan_directory(dir.path());
    assert_eq!(found.len(), 2);
}
