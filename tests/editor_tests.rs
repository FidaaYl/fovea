use std::sync::Arc;
use std::time::Duration;

use fovea::core::decoder::decode_image;
use fovea::core::editor::{apply_adjustments, export_image};
use fovea::core::formats::ExportFormat;
use fovea::models::{CropRect, EditAdjustments, RgbaFrame};
use tempfile::tempdir;

fn make_frame(w: u32, h: u32, rgba: [u8; 4]) -> RgbaFrame {
    let mut pixels = Vec::with_capacity((w * h * 4) as usize);
    for _ in 0..(w * h) {
        pixels.extend_from_slice(&rgba);
    }
    RgbaFrame {
        width: w,
        height: h,
        pixels: Arc::new(pixels),
        delay: Duration::from_millis(100),
    }
}

#[test]
fn rotate_and_crop_adjust_dimensions_properly() {
    let frame = make_frame(100, 60, [100, 150, 200, 255]);
    let mut adj = EditAdjustments::default();
    adj.rotate_cw();
    let rotated = apply_adjustments(&frame, &adj);
    assert_eq!(rotated.dimensions(), (60, 100));

    adj.crop = Some(CropRect {
        x: 0.25,
        y: 0.25,
        width: 0.5,
        height: 0.5,
    });
    let cropped = apply_adjustments(&frame, &adj);
    assert_eq!(cropped.dimensions(), (30, 50));
}

#[test]
fn brightness_and_grayscale_saturation_transform_pixels() {
    let frame = make_frame(8, 8, [200, 100, 50, 255]);
    let adj_bright = EditAdjustments {
        brightness: 0.2,
        ..Default::default()
    };
    let brighter = apply_adjustments(&frame, &adj_bright);
    assert!(brighter.get_pixel(0, 0)[0] > 200);

    let adj_gray = EditAdjustments {
        saturation: -1.0,
        ..Default::default()
    };
    let gray = apply_adjustments(&frame, &adj_gray);
    let px = gray.get_pixel(0, 0);
    assert!((px[0] as i32 - px[1] as i32).abs() <= 1);
    assert!((px[1] as i32 - px[2] as i32).abs() <= 1);
}

#[test]
fn export_and_redecode_all_supported_export_formats() {
    let dir = tempdir().unwrap();
    let frame = make_frame(32, 24, [224, 122, 71, 255]);
    let rgba = apply_adjustments(&frame, &EditAdjustments::default());

    for fmt in ExportFormat::all() {
        let dest = dir.path().join(format!("sample.{}", fmt.extension()));
        export_image(&rgba, &dest, *fmt, 90).expect("export should succeed");
        assert!(dest.exists(), "exported {:?} missing", fmt);

        let decoded = decode_image(&dest).expect("re-decode should succeed");
        assert_eq!(decoded.metadata.original_width, 32);
        assert_eq!(decoded.metadata.original_height, 24);
    }
}

#[test]
fn corrupted_image_returns_graceful_error() {
    let dir = tempdir().unwrap();
    let bad = dir.path().join("corrupt.png");
    std::fs::write(&bad, b"this is definitely not a valid png image").unwrap();
    let res = decode_image(&bad);
    assert!(res.is_err());
}

#[test]
fn svg_decodes_cleanly_via_resvg() {
    let dir = tempdir().unwrap();
    let svg_path = dir.path().join("mark.svg");
    std::fs::write(
        &svg_path,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128"><circle cx="64" cy="64" r="48" fill="#E07A47"/></svg>"##,
    )
    .unwrap();
    let decoded = decode_image(&svg_path).expect("SVG should decode cleanly");
    assert_eq!(decoded.metadata.original_width, 128);
    assert_eq!(decoded.metadata.original_height, 128);
    assert!(decoded.metadata.has_alpha);
    assert!(decoded.primary_frame().width >= 1024);
}
