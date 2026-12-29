use std::fs;

use fovea::core::file_ops::{
    copy_file_to_dir, delete_file, move_file_to_dir, rename_file, validate_filename,
};
use tempfile::tempdir;

#[test]
fn validate_filename_rejects_invalid_windows_names() {
    assert!(validate_filename("good_photo-01.png").is_ok());
    assert!(validate_filename("").is_err());
    assert!(validate_filename("   ").is_err());
    assert!(validate_filename("..").is_err());
    assert!(validate_filename("bad/name.png").is_err());
    assert!(validate_filename("bad\\name.png").is_err());
    assert!(validate_filename("bad:name.png").is_err());
    assert!(validate_filename("bad*name.png").is_err());
    assert!(validate_filename("trailing.").is_err());
    assert!(validate_filename("trailing ").is_err());
}

#[test]
fn rename_file_prevents_silent_overwrite() {
    let dir = tempdir().unwrap();
    let a = dir.path().join("a.png");
    let b = dir.path().join("b.png");
    fs::write(&a, b"alpha").unwrap();
    fs::write(&b, b"beta").unwrap();

    assert!(rename_file(&a, "b.png").is_err());
    let renamed = rename_file(&a, "c.png").unwrap();
    assert!(renamed.exists());
    assert!(!a.exists());
    assert_eq!(fs::read_to_string(&b).unwrap(), "beta");
}

#[test]
fn copy_file_creates_unique_name_on_collision() {
    let src_dir = tempdir().unwrap();
    let dst_dir = tempdir().unwrap();
    let src = src_dir.path().join("shot.png");
    fs::write(&src, b"pixels").unwrap();

    let first = copy_file_to_dir(&src, dst_dir.path()).unwrap();
    let second = copy_file_to_dir(&src, dst_dir.path()).unwrap();
    assert_ne!(first, second);
    assert!(first.exists());
    assert!(second.exists());
    assert!(
        second
            .file_name()
            .unwrap()
            .to_string_lossy()
            .contains("(1)")
    );
}

#[test]
fn move_and_permanent_delete_work() {
    let src_dir = tempdir().unwrap();
    let dst_dir = tempdir().unwrap();
    let src = src_dir.path().join("move_me.png");
    fs::write(&src, b"data").unwrap();

    let moved = move_file_to_dir(&src, dst_dir.path()).unwrap();
    assert!(!src.exists());
    assert!(moved.exists());

    delete_file(&moved, false).unwrap();
    assert!(!moved.exists());
}
