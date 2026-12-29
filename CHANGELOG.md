# Changelog

All notable changes to **Fovea** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0] - 2026-12-26

### Added
- **Core Viewer**: Instant native rendering built with Rust, `eframe`, and `egui` (`glow` OpenGL backend).
- **Multi-Format Support**: JPEG, PNG, WebP (static & animated), GIF (static & animated), BMP, TIFF, ICO, SVG (`resvg`), QOI, TGA, HDR, PNM, DDS, and Farbfeld. Graceful handling for AVIF/HEIC/corrupted/oversized files.
- **Navigation & Slideshow**: Previous/next, first/last, random jump, arrow keys, configurable mouse-wheel navigation, and slideshow mode with configurable interval, loop, and shuffle.
- **Zoom & Pan**: Smooth cursor-centered wheel zoom, Fit, Fill, Fit Width, Fit Height, Actual Size (100%), drag panning, double-click zoom toggle, optional pixel grid at high zoom, and fullscreen/borderless viewing.
- **Virtualized Filmstrip & Library**: Smooth thumbnail strip handling thousands of images without blocking, persistent disk thumbnail cache, subfolder browser, live search, format filters, sorting (name/date/size/type, natural alphanumeric order), Favorites, and Recent Files.
- **Image Information & EXIF**: Collapsible inspector displaying file attributes, resolution, megapixels, aspect ratio, color depth, transparency, animation frames, decode timing, and camera EXIF metadata (make, model, lens, exposure, ISO, GPS).
- **Non-Destructive Editing & Export**: Rotate left/right, flip horizontal/vertical, interactive rule-of-thirds crop with aspect presets, parallel brightness/contrast/saturation adjustments, Reset All, and Save As / Export to PNG, JPEG, WebP, BMP, TIFF, GIF, and ICO without overwriting originals.
- **File Management**: Rename with validation, Recycle Bin / permanent delete with confirmation, copy/move to folder, copy image pixels or path to clipboard, reveal in File Explorer, and drag-and-drop opening.
- **Design System & Customization**: Obsidian Studio (dark), Gallery Paper (light), and System theme detection; configurable canvas backgrounds (checkerboard, charcoal, 18% gray, light, black); custom vector icon set; customizable keyboard shortcuts; persistent window geometry and preferences.
- **Tests & Benchmarks**: Integration test suite covering formats, scanner, LRU cache, editor, export round-trips, file operations, metadata, and settings persistence, plus a core benchmark example.
