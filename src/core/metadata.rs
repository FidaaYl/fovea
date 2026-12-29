use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use chrono::{DateTime, Local};
use exif::{In, Tag};

use crate::models::ExifInfo;

/// Extracts EXIF metadata from JPEG, TIFF, WebP, or other EXIF-bearing files.
/// Never fails catastrophically: missing or malformed EXIF returns an empty `ExifInfo`.
pub fn extract_exif(path: &Path) -> ExifInfo {
    let mut info = ExifInfo::default();
    let file = match File::open(path) {
        Ok(f) => f,
        Err(_) => return info,
    };
    let mut reader = BufReader::new(file);
    let exif_data = match exif::Reader::new().read_from_container(&mut reader) {
        Ok(data) => data,
        Err(_) => return info,
    };

    let get_str = |tag: Tag| -> Option<String> {
        exif_data
            .get_field(tag, In::PRIMARY)
            .map(|f| f.display_value().with_unit(&exif_data).to_string())
            .map(|s| s.trim().trim_matches('"').to_string())
            .filter(|s| !s.is_empty())
    };

    info.camera_make = get_str(Tag::Make);
    info.camera_model = get_str(Tag::Model);
    info.lens_model = get_str(Tag::LensModel);
    info.date_taken = get_str(Tag::DateTimeOriginal).or_else(|| get_str(Tag::DateTime));
    info.focal_length = get_str(Tag::FocalLength);
    info.aperture = get_str(Tag::FNumber);
    info.shutter_speed = get_str(Tag::ExposureTime);
    info.iso = get_str(Tag::PhotographicSensitivity).map(|s| format!("ISO {}", s));
    info.exposure_bias = get_str(Tag::ExposureBiasValue);
    info.flash = get_str(Tag::Flash);
    info.white_balance = get_str(Tag::WhiteBalance);
    info.software = get_str(Tag::Software);
    info.color_space = get_str(Tag::ColorSpace);

    if let Some(field) = exif_data.get_field(Tag::Orientation, In::PRIMARY)
        && let Some(val) = field.value.get_uint(0)
    {
        info.orientation = Some(val);
    }

    info.gps_coordinates = format_gps(&exif_data);
    info
}

fn format_gps(exif_data: &exif::Exif) -> Option<String> {
    let lat = exif_data.get_field(Tag::GPSLatitude, In::PRIMARY)?;
    let lat_ref = exif_data.get_field(Tag::GPSLatitudeRef, In::PRIMARY)?;
    let lon = exif_data.get_field(Tag::GPSLongitude, In::PRIMARY)?;
    let lon_ref = exif_data.get_field(Tag::GPSLongitudeRef, In::PRIMARY)?;

    let lat_deg = dms_to_decimal(&lat.value)?;
    let lon_deg = dms_to_decimal(&lon.value)?;
    let lat_s = lat_ref.display_value().to_string();
    let lon_s = lon_ref.display_value().to_string();

    let lat_sign = if lat_s.contains('S') { -1.0 } else { 1.0 };
    let lon_sign = if lon_s.contains('W') { -1.0 } else { 1.0 };

    Some(format!(
        "{:.5}, {:.5}",
        lat_deg * lat_sign,
        lon_deg * lon_sign
    ))
}

fn dms_to_decimal(val: &exif::Value) -> Option<f64> {
    if let exif::Value::Rational(ref list) = *val
        && list.len() >= 3
    {
        let d = list[0].to_f64();
        let m = list[1].to_f64();
        let s = list[2].to_f64();
        if d.is_finite() && m.is_finite() && s.is_finite() {
            return Some(d + m / 60.0 + s / 3600.0);
        }
    }
    None
}

/// Format a `SystemTime` into a clean human-readable local timestamp.
pub fn format_system_time(time: Option<std::time::SystemTime>) -> String {
    match time {
        Some(t) => {
            let dt: DateTime<Local> = DateTime::from(t);
            dt.format("%Y-%m-%d %H:%M").to_string()
        }
        None => "—".to_string(),
    }
}

/// Describe image bit depth and color model nicely.
pub fn color_type_label(color: image::ColorType) -> (&'static str, bool) {
    match color {
        image::ColorType::L8 => ("8-bit Grayscale", false),
        image::ColorType::La8 => ("8-bit Grayscale + Alpha", true),
        image::ColorType::Rgb8 => ("24-bit RGB", false),
        image::ColorType::Rgba8 => ("32-bit RGBA", true),
        image::ColorType::L16 => ("16-bit Grayscale", false),
        image::ColorType::La16 => ("16-bit Grayscale + Alpha", true),
        image::ColorType::Rgb16 => ("48-bit RGB", false),
        image::ColorType::Rgba16 => ("64-bit RGBA", true),
        image::ColorType::Rgb32F => ("96-bit Float RGB", false),
        image::ColorType::Rgba32F => ("128-bit Float RGBA", true),
        _ => ("RGB", false),
    }
}
