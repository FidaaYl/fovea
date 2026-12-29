use std::path::PathBuf;

use fovea::config::{MAX_RECENT_FILES, Settings, ShortcutAction};
use fovea::models::{CanvasBackground, ThemeMode};
use tempfile::tempdir;

#[test]
fn settings_roundtrip_and_clamping() {
    let dir = tempdir().unwrap();
    let cfg = dir.path().join("settings.json");

    let s = Settings {
        theme: ThemeMode::Light,
        canvas_background: CanvasBackground::MidGray,
        thumbnail_size: 999.0,         // should clamp on load
        slideshow_interval_secs: 0.01, // should clamp on load
        memory_cache_mb: 4,            // should clamp on load
        ..Default::default()
    };
    s.save_to(&cfg).unwrap();

    let loaded = Settings::load_from(&cfg).unwrap();
    assert_eq!(loaded.theme, ThemeMode::Light);
    assert_eq!(loaded.canvas_background, CanvasBackground::MidGray);
    assert_eq!(loaded.thumbnail_size, 160.0);
    assert_eq!(loaded.slideshow_interval_secs, 0.5);
    assert_eq!(loaded.memory_cache_mb, 64);
    assert!(!loaded.shortcuts.hint(ShortcutAction::NextImage).is_empty());
}

#[test]
fn recents_deduplicate_and_cap_length() {
    let mut s = Settings::default();
    for i in 0..(MAX_RECENT_FILES + 10) {
        s.add_recent(&PathBuf::from(format!("/imgs/{}.png", i)));
    }
    assert_eq!(s.recent_files.len(), MAX_RECENT_FILES);

    let repeat = PathBuf::from(format!("/imgs/{}.png", MAX_RECENT_FILES + 2));
    s.add_recent(&repeat);
    assert_eq!(s.recent_files[0], repeat);
    assert_eq!(s.recent_files.len(), MAX_RECENT_FILES);
}

#[test]
fn favorite_toggle_and_path_reference_updates() {
    let mut s = Settings::default();
    let a = PathBuf::from("/imgs/a.png");
    let b = PathBuf::from("/imgs/b.png");

    assert!(s.toggle_favorite(&a));
    assert!(s.is_favorite(&a));
    s.add_recent(&a);

    s.update_path_references(&a, Some(&b));
    assert!(!s.is_favorite(&a));
    assert!(s.is_favorite(&b));
    assert_eq!(s.recent_files[0], b);

    s.update_path_references(&b, None);
    assert!(!s.is_favorite(&b));
    assert!(s.recent_files.is_empty());
}
