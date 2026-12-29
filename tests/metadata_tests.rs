use std::path::PathBuf;

use fovea::core::metadata::{color_type_label, extract_exif, format_system_time};
use fovea::models::{ExifInfo, ImageMetadata};
use image::ColorType;

#[test]
fn aspect_ratio_and_megapixels_calculate_cleanly() {
    let meta = ImageMetadata {
        path: PathBuf::from("test.jpg"),
        file_name: "test.jpg".to_string(),
        extension: "jpg".to_string(),
        format_name: "JPEG".to_string(),
        file_size: 1000,
        width: 1920,
        height: 1080,
        original_width: 1920,
        original_height: 1080,
        color_depth: Some("24-bit RGB".to_string()),
        has_alpha: false,
        is_animated: false,
        frame_count: 1,
        is_downsampled: false,
        modified: None,
        exif: ExifInfo::default(),
        decode_time_ms: 4.2,
    };
    assert_eq!(meta.aspect_ratio_label(), "16:9");
    assert!((meta.megapixels() - 2.0736).abs() < 0.001);
}

#[test]
fn missing_exif_returns_empty_without_panicking() {
    let info = extract_exif(&PathBuf::from("nonexistent_file.jpg"));
    assert!(info.is_empty());
    assert_eq!(format_system_time(None), "—");
}

#[test]
fn color_depth_labels_detect_alpha() {
    assert_eq!(color_type_label(ColorType::Rgba8), ("32-bit RGBA", true));
    assert_eq!(color_type_label(ColorType::Rgb8), ("24-bit RGB", false));
    assert_eq!(
        color_type_label(ColorType::L16),
        ("16-bit Grayscale", false)
    );
}
