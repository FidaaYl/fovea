use std::path::Path;

use fovea::core::formats::{
    ExportFormat, extension_lower, extension_matches_filter, format_display_name, format_file_size,
    is_image_path, is_optional_codec_extension, is_supported_extension, is_svg_path,
};

#[test]
fn detects_supported_extensions_case_insensitively() {
    for ext in [
        "jpg", "JPG", "jpeg", "png", "WebP", "gif", "bmp", "tif", "tiff", "ico", "svg", "qoi",
        "tga", "hdr",
    ] {
        assert!(
            is_supported_extension(ext),
            "expected {} to be supported",
            ext
        );
    }
    assert!(!is_supported_extension("txt"));
    assert!(!is_supported_extension("rs"));
    assert!(!is_supported_extension("exe"));
    assert!(!is_supported_extension(""));
}

#[test]
fn detects_optional_codecs_separately() {
    assert!(is_optional_codec_extension("avif"));
    assert!(is_optional_codec_extension("HEIC"));
    assert!(is_optional_codec_extension("heif"));
    assert!(is_image_path(Path::new("photo.avif")));
    assert!(is_image_path(Path::new("iphone.heic")));
}

#[test]
fn svg_detection_works() {
    assert!(is_svg_path(Path::new("logo.svg")));
    assert!(is_svg_path(Path::new("ICON.SVGZ")));
    assert!(!is_svg_path(Path::new("photo.png")));
}

#[test]
fn extension_filter_groups_aliases() {
    assert!(extension_matches_filter("jpg", "jpg"));
    assert!(extension_matches_filter("jpeg", "jpg"));
    assert!(extension_matches_filter("jfif", "jpg"));
    assert!(!extension_matches_filter("png", "jpg"));
    assert!(extension_matches_filter("tif", "tiff"));
    assert!(extension_matches_filter("tiff", "tiff"));
    assert!(extension_matches_filter("svgz", "svg"));
    assert!(extension_matches_filter("webp", ""));
}

#[test]
fn format_labels_and_file_sizes() {
    assert_eq!(format_display_name("jpeg"), "JPEG");
    assert_eq!(format_display_name("webp"), "WebP");
    assert_eq!(format_display_name("svg"), "SVG");
    assert_eq!(format_file_size(0), "0 B");
    assert_eq!(format_file_size(512), "512 B");
    assert_eq!(format_file_size(2048), "2.0 KB");
    assert_eq!(format_file_size(5 * 1024 * 1024), "5.00 MB");
    assert_eq!(extension_lower(Path::new("C:/dir/My.Photo.PNG")), "png");
}

#[test]
fn export_format_roundtrip_from_path() {
    assert_eq!(
        ExportFormat::from_path(Path::new("out.png")),
        Some(ExportFormat::Png)
    );
    assert_eq!(
        ExportFormat::from_path(Path::new("out.jpg")),
        Some(ExportFormat::Jpeg)
    );
    assert_eq!(
        ExportFormat::from_path(Path::new("out.jpeg")),
        Some(ExportFormat::Jpeg)
    );
    assert_eq!(
        ExportFormat::from_path(Path::new("out.webp")),
        Some(ExportFormat::WebP)
    );
    assert_eq!(
        ExportFormat::from_path(Path::new("out.bmp")),
        Some(ExportFormat::Bmp)
    );
    assert_eq!(
        ExportFormat::from_path(Path::new("out.tiff")),
        Some(ExportFormat::Tiff)
    );
    assert_eq!(
        ExportFormat::from_path(Path::new("out.gif")),
        Some(ExportFormat::Gif)
    );
    assert_eq!(
        ExportFormat::from_path(Path::new("out.ico")),
        Some(ExportFormat::Ico)
    );
    assert_eq!(ExportFormat::from_path(Path::new("out.txt")), None);
}
