use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageFormat, RgbaImage};
use rayon::prelude::*;

use crate::core::formats::ExportFormat;
use crate::error::{FoveaError, FoveaResult};
use crate::models::{CropRect, EditAdjustments, RgbaFrame};

/// Apply geometry (crop, rotate, flip) and color (brightness, contrast, saturation)
/// adjustments to produce a new RGBA image without modifying the source buffer.
pub fn apply_adjustments(frame: &RgbaFrame, adj: &EditAdjustments) -> RgbaImage {
    let base = RgbaImage::from_raw(frame.width, frame.height, frame.pixels.as_ref().clone())
        .unwrap_or_else(|| RgbaImage::new(1, 1));
    let mut img = DynamicImage::ImageRgba8(base);

    // 1. Rotate / flip first so crop matches what the user sees
    img = match adj.rotation_deg % 360 {
        90 => img.rotate90(),
        180 => img.rotate180(),
        270 => img.rotate270(),
        _ => img,
    };
    if adj.flip_horizontal {
        img = img.fliph();
    }
    if adj.flip_vertical {
        img = img.flipv();
    }

    // 2. Crop in oriented coordinates
    if let Some(crop) = adj.crop
        && !crop.is_full()
    {
        img = crop_image(&img, crop);
    }

    let mut rgba = img.to_rgba8();

    // 3. Per-pixel color adjustments (parallelized across rows with rayon)
    if adj.has_color_adjustments() {
        apply_color_adjustments_in_place(&mut rgba, adj.brightness, adj.contrast, adj.saturation);
    }

    rgba
}

/// Crop an image using normalized `[0.0, 1.0]` coordinates.
pub fn crop_image(img: &DynamicImage, crop: CropRect) -> DynamicImage {
    let c = crop.clamped();
    let w = img.width().max(1);
    let h = img.height().max(1);
    let x = ((c.x * w as f32).round() as u32).min(w - 1);
    let y = ((c.y * h as f32).round() as u32).min(h - 1);
    let cw = ((c.width * w as f32).round() as u32).clamp(1, w - x);
    let ch = ((c.height * h as f32).round() as u32).clamp(1, h - y);
    img.crop_imm(x, y, cw, ch)
}

/// Fast parallel brightness / contrast / saturation filter in-place.
pub fn apply_color_adjustments_in_place(
    rgba: &mut RgbaImage,
    brightness: f32,
    contrast: f32,
    saturation: f32,
) {
    let b_offset = brightness * 255.0;
    // Map [-1, 1] contrast into smooth slope [0.25, 2.5] with 0.0 -> 1.0
    let c_factor = if contrast >= 0.0 {
        1.0 + contrast * 1.5
    } else {
        1.0 + contrast * 0.75
    };
    let s_factor = (1.0 + saturation).max(0.0);

    rgba.as_mut().par_chunks_exact_mut(4).for_each(|px| {
        let mut r = px[0] as f32;
        let mut g = px[1] as f32;
        let mut b = px[2] as f32;

        // Brightness + Contrast around midpoint 128
        r = (r - 128.0) * c_factor + 128.0 + b_offset;
        g = (g - 128.0) * c_factor + 128.0 + b_offset;
        b = (b - 128.0) * c_factor + 128.0 + b_offset;

        // Saturation using Rec. 709 luminance weights
        if (s_factor - 1.0).abs() >= 0.001 {
            let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            r = luma + (r - luma) * s_factor;
            g = luma + (g - luma) * s_factor;
            b = luma + (b - luma) * s_factor;
        }

        px[0] = r.round().clamp(0.0, 255.0) as u8;
        px[1] = g.round().clamp(0.0, 255.0) as u8;
        px[2] = b.round().clamp(0.0, 255.0) as u8;
    });
}

/// Export an RGBA image to disk in the specified format. Never silently overwrites existing files
/// unless caller explicitly passed a confirmed destination path.
pub fn export_image(
    rgba: &RgbaImage,
    dest: &Path,
    format: ExportFormat,
    jpeg_quality: u8,
) -> FoveaResult<()> {
    let dyn_img = DynamicImage::ImageRgba8(rgba.clone());

    match format {
        ExportFormat::Jpeg => {
            let rgb = flatten_onto_white(rgba);
            let file = File::create(dest).map_err(|source| FoveaError::Io {
                path: Some(dest.to_path_buf()),
                source,
            })?;
            let writer = BufWriter::new(file);
            let mut encoder = JpegEncoder::new_with_quality(writer, jpeg_quality.clamp(1, 100));
            encoder.encode_image(&rgb).map_err(|e| FoveaError::Encode {
                path: dest.to_path_buf(),
                message: e.to_string(),
            })?;
        }
        ExportFormat::Png => {
            dyn_img
                .save_with_format(dest, ImageFormat::Png)
                .map_err(|e| FoveaError::Encode {
                    path: dest.to_path_buf(),
                    message: e.to_string(),
                })?;
        }
        ExportFormat::WebP => {
            dyn_img
                .save_with_format(dest, ImageFormat::WebP)
                .map_err(|e| FoveaError::Encode {
                    path: dest.to_path_buf(),
                    message: e.to_string(),
                })?;
        }
        ExportFormat::Bmp => {
            let rgb = flatten_onto_white(rgba);
            rgb.save_with_format(dest, ImageFormat::Bmp)
                .map_err(|e| FoveaError::Encode {
                    path: dest.to_path_buf(),
                    message: e.to_string(),
                })?;
        }
        ExportFormat::Tiff => {
            dyn_img
                .save_with_format(dest, ImageFormat::Tiff)
                .map_err(|e| FoveaError::Encode {
                    path: dest.to_path_buf(),
                    message: e.to_string(),
                })?;
        }
        ExportFormat::Gif => {
            dyn_img
                .save_with_format(dest, ImageFormat::Gif)
                .map_err(|e| FoveaError::Encode {
                    path: dest.to_path_buf(),
                    message: e.to_string(),
                })?;
        }
        ExportFormat::Ico => {
            let resized = if dyn_img.width() > 256 || dyn_img.height() > 256 {
                dyn_img.resize(256, 256, FilterType::Lanczos3)
            } else {
                dyn_img
            };
            resized
                .save_with_format(dest, ImageFormat::Ico)
                .map_err(|e| FoveaError::Encode {
                    path: dest.to_path_buf(),
                    message: e.to_string(),
                })?;
        }
    }

    Ok(())
}

/// Composite transparent RGBA pixels against white when saving to non-alpha formats (JPEG/BMP).
fn flatten_onto_white(rgba: &RgbaImage) -> image::RgbImage {
    let (w, h) = rgba.dimensions();
    let mut rgb = image::RgbImage::new(w, h);
    for (x, y, px) in rgba.enumerate_pixels() {
        let a = px[3] as f32 / 255.0;
        let r = (px[0] as f32 * a + 255.0 * (1.0 - a)).round() as u8;
        let g = (px[1] as f32 * a + 255.0 * (1.0 - a)).round() as u8;
        let b = (px[2] as f32 * a + 255.0 * (1.0 - a)).round() as u8;
        rgb.put_pixel(x, y, image::Rgb([r, g, b]));
    }
    rgb
}
