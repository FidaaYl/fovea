use std::fs::{self, File};
use std::io::BufReader;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use image::codecs::gif::GifDecoder;
use image::codecs::webp::WebPDecoder;
use image::imageops::FilterType;
use image::{AnimationDecoder, ColorType, DynamicImage, ImageDecoder, ImageReader, Limits};
use resvg::tiny_skia;
use resvg::usvg;

use crate::core::formats::{
    extension_lower, format_display_name, is_optional_codec_extension, is_svg_path,
};
use crate::core::metadata::{color_type_label, extract_exif};
use crate::error::{FoveaError, FoveaResult};
use crate::models::{DecodedImage, ImageMetadata, RgbaFrame};

/// Maximum dimension uploaded to GPU texture (safe for OpenGL 3.3+ including integrated GPUs).
pub const MAX_TEXTURE_DIM: u32 = 8192;
/// Safety cap on decoded image pixels to protect RAM from decompression bombs.
pub const MAX_DECODE_PIXELS: u64 = 160_000_000;
/// Maximum animated frames kept in RAM simultaneously.
pub const MAX_ANIMATION_FRAMES: usize = 300;
/// Maximum SVG render dimension.
pub const MAX_SVG_DIM: u32 = 2048;

/// Decode an image file completely (including EXIF orientation, SVG rasterization,
/// and animation frames for GIF / animated WebP).
pub fn decode_image(path: &Path) -> FoveaResult<DecodedImage> {
    let start = Instant::now();
    let ext = extension_lower(path);
    let file_meta = fs::metadata(path).map_err(|source| FoveaError::Io {
        path: Some(path.to_path_buf()),
        source,
    })?;
    let file_size = file_meta.len();
    let modified = file_meta.modified().ok();
    let file_name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();

    if is_svg_path(path) {
        return decode_svg(path, file_name, ext, file_size, modified, start);
    }

    if is_optional_codec_extension(&ext) {
        return Err(FoveaError::UnsupportedFormat(format!(
            "{} (codec not bundled in this pure-Rust build; convert to WebP/PNG/JPEG for full support)",
            format_display_name(&ext)
        )));
    }

    // Attempt animated decode for GIF and WebP first.
    if ext == "gif" {
        if let Ok(decoded) = decode_animated_gif(path, &file_name, &ext, file_size, modified, start)
        {
            return Ok(decoded);
        }
    } else if ext == "webp"
        && let Ok(Some(decoded)) =
            decode_animated_webp(path, &file_name, &ext, file_size, modified, start)
    {
        return Ok(decoded);
    }

    let exif = extract_exif(path);
    let mut reader = ImageReader::open(path)
        .map_err(|source| FoveaError::Io {
            path: Some(path.to_path_buf()),
            source,
        })?
        .with_guessed_format()
        .map_err(|e| FoveaError::Decode {
            path: path.to_path_buf(),
            message: e.to_string(),
        })?;

    let mut limits = Limits::default();
    limits.max_image_width = Some(32_768);
    limits.max_image_height = Some(32_768);
    limits.max_alloc = Some(768 * 1024 * 1024); // 768 MB max alloc
    reader.limits(limits);

    let decoder = reader.into_decoder().map_err(|e| FoveaError::Decode {
        path: path.to_path_buf(),
        message: e.to_string(),
    })?;

    let (raw_w, raw_h) = decoder.dimensions();
    if (raw_w as u64) * (raw_h as u64) > MAX_DECODE_PIXELS {
        return Err(FoveaError::ImageTooLarge {
            width: raw_w,
            height: raw_h,
            max_pixels: MAX_DECODE_PIXELS,
        });
    }

    let color_type = decoder.color_type();
    let (color_label, has_alpha_type) = color_type_label(color_type);
    let dyn_img = DynamicImage::from_decoder(decoder).map_err(|e| FoveaError::Decode {
        path: path.to_path_buf(),
        message: e.to_string(),
    })?;

    let oriented = apply_exif_orientation(dyn_img, exif.orientation);
    let orig_w = oriented.width();
    let orig_h = oriented.height();

    let (display_img, is_downsampled) = clamp_for_gpu(oriented, MAX_TEXTURE_DIM);
    let rgba = display_img.to_rgba8();
    let (disp_w, disp_h) = rgba.dimensions();
    let has_alpha = has_alpha_type || has_transparent_pixel(&rgba);

    let format_name = if ext.is_empty() {
        "Image".to_string()
    } else {
        format_display_name(&ext).to_string()
    };

    let metadata = ImageMetadata {
        path: path.to_path_buf(),
        file_name,
        extension: ext,
        format_name,
        file_size,
        width: disp_w,
        height: disp_h,
        original_width: orig_w,
        original_height: orig_h,
        color_depth: Some(color_label.to_string()),
        has_alpha,
        is_animated: false,
        frame_count: 1,
        is_downsampled,
        modified,
        exif,
        decode_time_ms: start.elapsed().as_secs_f32() * 1000.0,
    };

    Ok(DecodedImage {
        path: path.to_path_buf(),
        frames: vec![RgbaFrame {
            width: disp_w,
            height: disp_h,
            pixels: Arc::new(rgba.into_raw()),
            delay: Duration::from_millis(100),
        }],
        metadata,
    })
}

/// Fast thumbnail decode targeting a square bounding box `max_size x max_size`.
pub fn decode_thumbnail(path: &Path, max_size: u32) -> FoveaResult<(u32, u32, Vec<u8>)> {
    let ext = extension_lower(path);
    if is_svg_path(path) {
        let data = fs::read(path).map_err(|source| FoveaError::Io {
            path: Some(path.to_path_buf()),
            source,
        })?;
        let opt = usvg::Options::default();
        let tree = usvg::Tree::from_data(&data, &opt).map_err(|e| FoveaError::Decode {
            path: path.to_path_buf(),
            message: e.to_string(),
        })?;
        let size = tree.size();
        let scale = (max_size as f32 / size.width().max(size.height()).max(1.0)).min(4.0);
        let tw = (size.width() * scale).round().max(1.0) as u32;
        let th = (size.height() * scale).round().max(1.0) as u32;
        let mut pixmap = tiny_skia::Pixmap::new(tw, th).ok_or_else(|| FoveaError::Decode {
            path: path.to_path_buf(),
            message: "Failed to allocate SVG thumbnail buffer".into(),
        })?;
        resvg::render(
            &tree,
            tiny_skia::Transform::from_scale(scale, scale),
            &mut pixmap.as_mut(),
        );
        return Ok((tw, th, unpremultiply_rgba(pixmap.data())));
    }

    if is_optional_codec_extension(&ext) {
        return Err(FoveaError::UnsupportedFormat(ext));
    }

    let mut reader = ImageReader::open(path)
        .map_err(|source| FoveaError::Io {
            path: Some(path.to_path_buf()),
            source,
        })?
        .with_guessed_format()
        .map_err(|e| FoveaError::Decode {
            path: path.to_path_buf(),
            message: e.to_string(),
        })?;

    let mut limits = Limits::default();
    limits.max_alloc = Some(512 * 1024 * 1024);
    reader.limits(limits);

    let img = reader.decode().map_err(|e| FoveaError::Decode {
        path: path.to_path_buf(),
        message: e.to_string(),
    })?;

    let exif = if matches!(ext.as_str(), "jpg" | "jpeg" | "tif" | "tiff") {
        extract_exif(path)
    } else {
        Default::default()
    };

    let thumb = if img.width() > max_size || img.height() > max_size {
        img.resize(max_size, max_size, FilterType::Triangle)
    } else {
        img
    };
    let oriented = apply_exif_orientation(thumb, exif.orientation);
    let rgba = oriented.to_rgba8();
    let (w, h) = rgba.dimensions();
    Ok((w, h, rgba.into_raw()))
}

fn decode_svg(
    path: &Path,
    file_name: String,
    ext: String,
    file_size: u64,
    modified: Option<std::time::SystemTime>,
    start: Instant,
) -> FoveaResult<DecodedImage> {
    let data = fs::read(path).map_err(|source| FoveaError::Io {
        path: Some(path.to_path_buf()),
        source,
    })?;
    let opt = usvg::Options::default();
    let tree = usvg::Tree::from_data(&data, &opt).map_err(|e| FoveaError::Decode {
        path: path.to_path_buf(),
        message: e.to_string(),
    })?;
    let size = tree.size();
    let orig_w = size.width().round().max(1.0) as u32;
    let orig_h = size.height().round().max(1.0) as u32;

    // Render SVG at high crisp resolution (at least 1024 on longest side, capped at MAX_SVG_DIM)
    let longest = size.width().max(size.height()).max(1.0);
    let target = longest.max(1024.0).min(MAX_SVG_DIM as f32);
    let scale = target / longest;
    let rw = (size.width() * scale).round().max(1.0) as u32;
    let rh = (size.height() * scale).round().max(1.0) as u32;

    let mut pixmap = tiny_skia::Pixmap::new(rw, rh).ok_or_else(|| FoveaError::Decode {
        path: path.to_path_buf(),
        message: "Failed to allocate SVG render surface".into(),
    })?;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );

    let pixels = unpremultiply_rgba(pixmap.data());
    let metadata = ImageMetadata {
        path: path.to_path_buf(),
        file_name,
        extension: ext,
        format_name: "SVG (Vector)".to_string(),
        file_size,
        width: rw,
        height: rh,
        original_width: orig_w,
        original_height: orig_h,
        color_depth: Some("Vector (32-bit RGBA)".to_string()),
        has_alpha: true,
        is_animated: false,
        frame_count: 1,
        is_downsampled: false,
        modified,
        exif: Default::default(),
        decode_time_ms: start.elapsed().as_secs_f32() * 1000.0,
    };

    Ok(DecodedImage {
        path: path.to_path_buf(),
        frames: vec![RgbaFrame {
            width: rw,
            height: rh,
            pixels: Arc::new(pixels),
            delay: Duration::from_millis(100),
        }],
        metadata,
    })
}

fn decode_animated_gif(
    path: &Path,
    file_name: &str,
    ext: &str,
    file_size: u64,
    modified: Option<std::time::SystemTime>,
    start: Instant,
) -> FoveaResult<DecodedImage> {
    let file = File::open(path).map_err(|source| FoveaError::Io {
        path: Some(path.to_path_buf()),
        source,
    })?;
    let decoder = GifDecoder::new(BufReader::new(file)).map_err(|e| FoveaError::Decode {
        path: path.to_path_buf(),
        message: e.to_string(),
    })?;
    let (orig_w, orig_h) = decoder.dimensions();
    if (orig_w as u64) * (orig_h as u64) > MAX_DECODE_PIXELS {
        return Err(FoveaError::ImageTooLarge {
            width: orig_w,
            height: orig_h,
            max_pixels: MAX_DECODE_PIXELS,
        });
    }

    let mut frames = Vec::new();
    let mut anim_bytes: usize = 0;
    const MAX_ANIM_BYTES: usize = 160 * 1024 * 1024;

    for frame_res in decoder.into_frames().take(MAX_ANIMATION_FRAMES) {
        let frame = frame_res.map_err(|e| FoveaError::Decode {
            path: path.to_path_buf(),
            message: e.to_string(),
        })?;
        let (num, den) = frame.delay().numer_denom_ms();
        let ms = num.checked_div(den).map_or(100, |v| v.max(16));
        let delay = Duration::from_millis(ms as u64);
        let rgba = frame.into_buffer();
        let (w, h) = rgba.dimensions();
        let raw = rgba.into_raw();
        anim_bytes = anim_bytes.saturating_add(raw.len());
        frames.push(RgbaFrame {
            width: w,
            height: h,
            pixels: Arc::new(raw),
            delay,
        });
        if anim_bytes >= MAX_ANIM_BYTES {
            break;
        }
    }

    if frames.is_empty() {
        return Err(FoveaError::Decode {
            path: path.to_path_buf(),
            message: "GIF contains no decodable frames".into(),
        });
    }

    let frame_count = frames.len();
    let is_animated = frame_count > 1;
    let metadata = ImageMetadata {
        path: path.to_path_buf(),
        file_name: file_name.to_string(),
        extension: ext.to_string(),
        format_name: if is_animated {
            "GIF (Animated)".to_string()
        } else {
            "GIF".to_string()
        },
        file_size,
        width: frames[0].width,
        height: frames[0].height,
        original_width: orig_w,
        original_height: orig_h,
        color_depth: Some("8-bit Indexed (RGBA)".to_string()),
        has_alpha: true,
        is_animated,
        frame_count,
        is_downsampled: false,
        modified,
        exif: Default::default(),
        decode_time_ms: start.elapsed().as_secs_f32() * 1000.0,
    };

    Ok(DecodedImage {
        path: path.to_path_buf(),
        frames,
        metadata,
    })
}

fn decode_animated_webp(
    path: &Path,
    file_name: &str,
    ext: &str,
    file_size: u64,
    modified: Option<std::time::SystemTime>,
    start: Instant,
) -> FoveaResult<Option<DecodedImage>> {
    let file = File::open(path).map_err(|source| FoveaError::Io {
        path: Some(path.to_path_buf()),
        source,
    })?;
    let decoder = WebPDecoder::new(BufReader::new(file)).map_err(|e| FoveaError::Decode {
        path: path.to_path_buf(),
        message: e.to_string(),
    })?;
    if !decoder.has_animation() {
        return Ok(None);
    }

    let (orig_w, orig_h) = decoder.dimensions();
    let mut frames = Vec::new();
    let mut anim_bytes: usize = 0;
    const MAX_ANIM_BYTES: usize = 160 * 1024 * 1024;

    for frame_res in decoder.into_frames().take(MAX_ANIMATION_FRAMES) {
        let frame = frame_res.map_err(|e| FoveaError::Decode {
            path: path.to_path_buf(),
            message: e.to_string(),
        })?;
        let (num, den) = frame.delay().numer_denom_ms();
        let ms = num.checked_div(den).map_or(100, |v| v.max(16));
        let rgba = frame.into_buffer();
        let (w, h) = rgba.dimensions();
        let raw = rgba.into_raw();
        anim_bytes = anim_bytes.saturating_add(raw.len());
        frames.push(RgbaFrame {
            width: w,
            height: h,
            pixels: Arc::new(raw),
            delay: Duration::from_millis(ms as u64),
        });
        if anim_bytes >= MAX_ANIM_BYTES {
            break;
        }
    }

    if frames.len() <= 1 {
        return Ok(None);
    }

    let frame_count = frames.len();
    let metadata = ImageMetadata {
        path: path.to_path_buf(),
        file_name: file_name.to_string(),
        extension: ext.to_string(),
        format_name: "WebP (Animated)".to_string(),
        file_size,
        width: frames[0].width,
        height: frames[0].height,
        original_width: orig_w,
        original_height: orig_h,
        color_depth: Some("32-bit RGBA".to_string()),
        has_alpha: true,
        is_animated: true,
        frame_count,
        is_downsampled: false,
        modified,
        exif: Default::default(),
        decode_time_ms: start.elapsed().as_secs_f32() * 1000.0,
    };

    Ok(Some(DecodedImage {
        path: path.to_path_buf(),
        frames,
        metadata,
    }))
}

fn clamp_for_gpu(img: DynamicImage, max_dim: u32) -> (DynamicImage, bool) {
    let (w, h) = (img.width(), img.height());
    if w > max_dim || h > max_dim {
        let resized = img.resize(max_dim, max_dim, FilterType::Lanczos3);
        (resized, true)
    } else {
        (img, false)
    }
}

/// Apply standard EXIF orientation tags (1..=8) so camera photos display upright.
pub fn apply_exif_orientation(img: DynamicImage, orientation: Option<u32>) -> DynamicImage {
    match orientation {
        Some(2) => img.fliph(),
        Some(3) => img.rotate180(),
        Some(4) => img.flipv(),
        Some(5) => img.rotate90().fliph(),
        Some(6) => img.rotate90(),
        Some(7) => img.rotate270().fliph(),
        Some(8) => img.rotate270(),
        _ => img,
    }
}

/// Sample alpha pixels quickly without scanning huge images byte-by-byte.
fn has_transparent_pixel(rgba: &image::RgbaImage) -> bool {
    let raw = rgba.as_raw();
    let total_pixels = raw.len() / 4;
    let step = (total_pixels / 4096).max(1);
    let mut i = 3;
    let stride = step * 4;
    while i < raw.len() {
        if raw[i] < 255 {
            return true;
        }
        i += stride;
    }
    false
}

/// Convert tiny-skia premultiplied RGBA buffer into straight RGBA8 expected by egui.
fn unpremultiply_rgba(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    for px in data.as_chunks::<4>().0 {
        let a = px[3];
        if a == 0 {
            out.extend_from_slice(&[0, 0, 0, 0]);
        } else if a == 255 {
            out.extend_from_slice(px);
        } else {
            let af = a as f32 / 255.0;
            let r = (px[0] as f32 / af).round().clamp(0.0, 255.0) as u8;
            let g = (px[1] as f32 / af).round().clamp(0.0, 255.0) as u8;
            let b = (px[2] as f32 / af).round().clamp(0.0, 255.0) as u8;
            out.extend_from_slice(&[r, g, b, a]);
        }
    }
    out
}

/// Re-export ColorType helper for callers inspecting formats.
pub fn is_high_bit_depth(color: ColorType) -> bool {
    matches!(
        color,
        ColorType::L16
            | ColorType::La16
            | ColorType::Rgb16
            | ColorType::Rgba16
            | ColorType::Rgb32F
            | ColorType::Rgba32F
    )
}
