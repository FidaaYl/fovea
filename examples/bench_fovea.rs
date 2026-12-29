//! Lightweight benchmark suite for Fovea core operations.
//! Run with: `cargo run --release --example bench_fovea`

use std::fs;
use std::sync::Arc;
use std::time::{Duration, Instant};

use fovea::core::decoder::{decode_image, decode_thumbnail};
use fovea::core::editor::apply_adjustments;
use fovea::core::scanner::{scan_directory, sort_entries};
use fovea::models::{EditAdjustments, RgbaFrame, SortDirection, SortOrder};
use image::{ImageFormat, RgbaImage};
use tempfile::tempdir;

fn make_gradient(w: u32, h: u32) -> RgbaImage {
    let mut img = RgbaImage::new(w, h);
    for (x, y, px) in img.enumerate_pixels_mut() {
        let r = ((x as f32 / w as f32) * 255.0) as u8;
        let g = ((y as f32 / h as f32) * 255.0) as u8;
        let b = ((((x + y) as f32) / (w + h) as f32) * 255.0) as u8;
        *px = image::Rgba([r, g, b, 255]);
    }
    img
}

fn main() {
    let dir = tempdir().expect("tempdir");

    // 1. Directory scan + natural sort of 2,000 entries
    let scan_dir = dir.path().join("many");
    fs::create_dir_all(&scan_dir).expect("mkdir");
    for i in 0..2000 {
        let name = format!("IMG_{}.jpg", (i * 37) % 2000 + 1);
        fs::write(scan_dir.join(name), b"").expect("write");
    }
    let t0 = Instant::now();
    let mut entries = scan_directory(&scan_dir);
    let scan_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let t1 = Instant::now();
    sort_entries(&mut entries, SortOrder::Name, SortDirection::Ascending);
    let sort_ms = t1.elapsed().as_secs_f64() * 1000.0;
    println!(
        "Scan 2,000 files:        {:.2} ms ({} entries)",
        scan_ms,
        entries.len()
    );
    println!("Natural sort 2,000:      {:.2} ms", sort_ms);

    // 2. Decode 4K (3840x2160) PNG, JPEG, WebP
    let img4k = make_gradient(3840, 2160);
    let p_png = dir.path().join("grad_4k.png");
    let p_jpg = dir.path().join("grad_4k.jpg");
    let p_webp = dir.path().join("grad_4k.webp");
    img4k
        .save_with_format(&p_png, ImageFormat::Png)
        .expect("save png");
    image::DynamicImage::ImageRgba8(img4k.clone())
        .to_rgb8()
        .save_with_format(&p_jpg, ImageFormat::Jpeg)
        .expect("save jpg");
    img4k
        .save_with_format(&p_webp, ImageFormat::WebP)
        .expect("save webp");

    for (label, path) in [
        ("4K PNG", &p_png),
        ("4K JPEG", &p_jpg),
        ("4K WebP", &p_webp),
    ] {
        let t = Instant::now();
        let d = decode_image(path).expect("decode");
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        println!(
            "Decode {:<8}:         {:.2} ms ({}x{}, {:.1} MB raw)",
            label,
            ms,
            d.metadata.width,
            d.metadata.height,
            d.byte_size() as f64 / (1024.0 * 1024.0)
        );
    }

    // 3. Thumbnail generation (192px) from 4K JPEG & PNG
    for (label, path) in [("4K JPEG", &p_jpg), ("4K PNG", &p_png)] {
        let t = Instant::now();
        let (w, h, _) = decode_thumbnail(path, 192).expect("thumb");
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        println!("Thumb 192px ({}):   {:.2} ms ({}x{})", label, ms, w, h);
    }

    // 4. Parallel color adjustments on 4K frame (brightness + contrast + saturation)
    let frame = RgbaFrame {
        width: 3840,
        height: 2160,
        pixels: Arc::new(img4k.into_raw()),
        delay: Duration::from_millis(100),
    };
    let adj = EditAdjustments {
        brightness: 0.15,
        contrast: 0.25,
        saturation: 0.30,
        ..Default::default()
    };
    let t = Instant::now();
    let edited = apply_adjustments(&frame, &adj);
    let ms = t.elapsed().as_secs_f64() * 1000.0;
    println!(
        "4K Color Adjust (rayon): {:.2} ms ({}x{})",
        ms,
        edited.width(),
        edited.height()
    );
}
