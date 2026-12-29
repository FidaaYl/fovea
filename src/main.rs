#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;

use eframe::egui::{self, IconData, Pos2, Vec2};
use fovea::app::{FoveaApp, LaunchOptions};
use fovea::config::Settings;
use fovea::models::ThemeMode;

fn load_app_icon() -> Option<IconData> {
    let bytes = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/fovea-icon-64.png"
    ));
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn parse_args() -> LaunchOptions {
    let mut opts = LaunchOptions::default();
    let mut args = std::env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--theme" => {
                if let Some(val) = args.next() {
                    opts.theme_override = match val.to_ascii_lowercase().as_str() {
                        "dark" => Some(ThemeMode::Dark),
                        "light" => Some(ThemeMode::Light),
                        "system" => Some(ThemeMode::System),
                        _ => None,
                    };
                }
            }
            "--panel" => {
                if let Some(val) = args.next() {
                    match val.to_ascii_lowercase().as_str() {
                        "info" | "inspector" => {
                            opts.open_inspector = Some(true);
                            opts.open_editor = Some(false);
                        }
                        "edit" | "editor" => {
                            opts.open_editor = Some(true);
                            opts.open_inspector = Some(false);
                        }
                        "none" => {
                            opts.open_inspector = Some(false);
                            opts.open_editor = Some(false);
                        }
                        _ => {}
                    }
                }
            }
            "--no-filmstrip" => opts.show_filmstrip = Some(false),
            "--filmstrip" => opts.show_filmstrip = Some(true),
            "--fullscreen" => opts.fullscreen = true,
            "--settings" => opts.open_settings = true,
            "--screenshot" => {
                if let Some(val) = args.next() {
                    opts.screenshot_path = Some(PathBuf::from(val));
                }
            }
            "--size" => {
                if let Some(val) = args.next()
                    && let Some((w, h)) = val.split_once('x')
                    && let (Ok(wf), Ok(hf)) = (w.parse::<f32>(), h.parse::<f32>())
                {
                    opts.window_size = Some([wf, hf]);
                }
            }
            other if !other.starts_with('-') => {
                if opts.initial_path.is_none() {
                    opts.initial_path = Some(PathBuf::from(other));
                }
            }
            _ => {}
        }
    }

    opts
}

fn main() -> eframe::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();

    let opts = parse_args();
    let saved = Settings::load();

    let size = opts
        .window_size
        .unwrap_or([saved.window.width, saved.window.height]);
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Fovea")
        .with_inner_size(Vec2::new(
            size[0].clamp(640.0, 3840.0),
            size[1].clamp(420.0, 2160.0),
        ))
        .with_min_inner_size(Vec2::new(640.0, 420.0))
        .with_position(Pos2::new(
            saved.window.x.clamp(0.0, 2500.0),
            saved.window.y.clamp(0.0, 1400.0),
        ))
        .with_drag_and_drop(true);

    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(icon);
    }

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Fovea",
        native_options,
        Box::new(move |cc| Ok(Box::new(FoveaApp::new(cc, opts)))),
    )
}
