<div align="center">
  <img src="assets/fovea-logo.svg" alt="Fovea Logo" width="88" height="88" />
  <h1>Fovea</h1>
  <p><strong>A fast, lightweight, precision desktop image viewer written in Rust.</strong></p>
  <p>
    <img src="https://img.shields.io/badge/Rust-2024%20Edition-E07A47?style=flat-square&logo=rust&logoColor=white" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-eframe%20%2F%20egui-262A34?style=flat-square" alt="egui" />
    <img src="https://img.shields.io/badge/Platform-Windows%2010%2F11%20(Portable)-262A34?style=flat-square" alt="Platform" />
    <img src="https://img.shields.io/badge/Binary-9.4%20MB-262A34?style=flat-square" alt="Binary Size" />
    <img src="https://img.shields.io/badge/License-MIT-4CA873?style=flat-square" alt="MIT License" />
  </p>
  <p>
    <a href="#features">Features</a> •
    <a href="#screenshots">Screenshots</a> •
    <a href="#supported-formats">Formats</a> •
    <a href="#benchmarks">Benchmarks</a> •
    <a href="#installation">Installation</a> •
    <a href="#keyboard-shortcuts">Shortcuts</a> •
    <a href="docs/ARCHITECTURE.md">Architecture</a>
  </p>
</div>

<p align="center">
  <img src="screenshots/main-dark.png" alt="Fovea main interface displaying an alpine landscape with the virtualized thumbnail filmstrip" width="100%" />
</p>

Fovea is built around one design rule: **the image comes first**. It launches as a single ~9.4 MB native executable with zero WebView runtime, zero external DLLs, fast GPU-accelerated rendering via OpenGL (`glow`), background multi-threaded decoding, and a restrained, neutral interface crafted for evaluating photographs and graphics accurately.

---

## Live Preview

<p align="center">
  <img src="screenshots/demo.gif" alt="Fovea feature walkthrough showing dark mode, EXIF inspector, non-destructive editor, checkerboard transparency, light mode, fullscreen, and settings" width="90%" />
</p>

---

## Features

### Viewing & Navigation
- **Instant Image Opening**: Open individual files, folders, command-line arguments, or drag and drop directly onto the canvas.
- **Directory Navigation**: Previous/next, first/last, random jump, arrow keys, optional mouse-wheel navigation, and automatic directory scanning without blocking the UI thread.
- **Smooth Zoom & Pan**: Cursor-centered mouse-wheel zoom, drag panning, double-click toggle between Fit and 100%, Fill Window, Fit Width, Fit Height, and an optional pixel grid when zoomed in ≥ 800%.
- **Distraction-Free Presentation**: True fullscreen (`F11`) and borderless (`Ctrl+B`) modes, customizable canvas backgrounds (Checkerboard, Charcoal, 18% Gray, Light, Pure Black), and configurable slideshow mode (`Space`) with interval, loop, and shuffle options.
- **Animated Playback**: Plays animated GIF and animated WebP sequences smoothly in-place.

### Library & Thumbnail Filmstrip
- **Virtualized Filmstrip**: Only renders and requests thumbnails inside the visible scroll viewport (plus a small lookahead window) so folders containing thousands of images stay responsive.
- **Background Decoding & Caching**: Dedicated primary decode, adjacent neighbor preload (±2), scanner, and bounded thumbnail worker threads with a byte-budgeted LRU RAM cache and persistent PNG disk thumbnail cache.
- **Search, Filter & Sort**: Live filename search, format filter chips (`JPEG`, `PNG`, `WebP`, `GIF`, `SVG`, `TIFF`, `BMP`, `ICO`), Favorites-only toggle, natural alphanumeric sorting (`IMG_2` before `IMG_10`), sort by name/date/size/type, and collapsible subfolder browsing.
- **Collections**: Dedicated `Folder`, `Favorites`, and `Recent` browsing modes persisted across sessions.

### Image Information & EXIF
- **File & Dimensions**: Filename, extension, format, size, modified date, original and preview resolution, megapixels, aspect ratio, color depth, transparency flag, animation frame count, and live decode timing in milliseconds.
- **Camera & EXIF Metadata**: Parses make, model, lens, date taken, focal length, aperture, shutter speed, ISO, exposure bias, white balance, flash, color space, software, and GPS coordinates via `kamadak-exif`. Auto-applies EXIF orientation tags.

### Non-Destructive Editing & Export
- **Transforms**: Rotate left/right 90°, flip horizontally/vertically.
- **Interactive Crop**: Rule-of-thirds overlay with draggable corner handles, movable crop frame, and aspect presets (`Free`, `1:1`, `4:3`, `3:2`, `16:9`).
- **Color Adjustments**: Parallelized (`rayon`) brightness, contrast, and saturation sliders with live debounced preview, double-click-to-reset labels, and Reset All.
- **Safe Export / Save As**: Export to PNG, JPEG (configurable quality), WebP, BMP, TIFF, GIF, or ICO. Originals are never silently overwritten.

### File Management & Customization
- **Quick Operations**: Rename with Windows-safe validation, delete with confirmation (OS Recycle Bin by default, permanent optional), copy/move to folder with collision protection, copy image pixels or file path to clipboard, and reveal in File Explorer.
- **Themes & Shortcuts**: Obsidian Studio (Dark), Gallery Paper (Light), and automatic System theme detection; fully customizable keyboard shortcuts; persistent window size, position, and preferences saved atomically to JSON.

---

## Screenshots

| Image Info & EXIF Inspector | Non-Destructive Adjust & Export |
| :---: | :---: |
| <img src="screenshots/info-exif.png" alt="Fovea Info and EXIF metadata panel" /> | <img src="screenshots/editor-panel.png" alt="Fovea non-destructive editing and export panel" /> |
| *Structured metadata panel with file stats, dimensions, decode timing, and camera EXIF fields.* | *Live non-destructive rotate, flip, crop, brightness, contrast, saturation, and Save As controls.* |

| Transparency Checkerboard | Gallery Paper (Light Theme) |
| :---: | :---: |
| <img src="screenshots/transparency-checkerboard.png" alt="Fovea checkerboard transparency rendering" /> | <img src="screenshots/main-light.png" alt="Fovea Gallery Paper light theme" /> |
| *Neutral checkerboard backdrop for inspecting PNG, WebP, SVG, and ICO alpha channels.* | *Cohesive light theme designed for accurate contrast and low eye strain.* |

| Fullscreen Mode | Settings & Keyboard Shortcuts |
| :---: | :---: |
| <img src="screenshots/fullscreen.png" alt="Fovea distraction-free fullscreen mode" /> | <img src="screenshots/settings-modal.png" alt="Fovea settings and shortcuts modal" /> |
| *Chrome hides completely for uninterrupted full-frame viewing (`F11` / `Esc`).* | *Configurable mouse wheel mode, slideshow, cache budget, theme, and key bindings.* |

---

## Supported Formats

| Format | View | Export / Save As | Notes |
|---|:---:|:---:|---|
| JPEG / JPG / JFIF | ✅ | ✅ | EXIF orientation & metadata, quality slider on export |
| PNG | ✅ | ✅ | 8/16-bit, RGB/RGBA/Grayscale, alpha checkerboard |
| WebP | ✅ | ✅ | Static & animated decoding |
| GIF | ✅ | ✅ | Static & animated playback |
| SVG / SVGZ | ✅ | — | Pure-Rust vector rasterization via `resvg` |
| TIFF / TIF | ✅ | ✅ | Includes EXIF extraction |
| BMP / DIB | ✅ | ✅ | Uncompressed & standard bitmaps |
| ICO | ✅ | ✅ | Auto-resized ≤ 256×256 on export |
| QOI, TGA, HDR, PNM, DDS, Farbfeld | ✅ | — | Via pure-Rust `image` crate decoders |
| AVIF / HEIC / HEIF | Gracefully handled | — | Displays a clear message (no external C codec DLLs bundled) |

Corrupted, unreadable, and oversized files (> 160 MP safety cap) fail gracefully without crashing the application. Images exceeding GPU texture dimensions (8192 px) are smoothly downsampled for preview while retaining original resolution in metadata.

---

## Benchmarks

Measured on Windows 10 (AMD Ryzen 5 5600GT, 16 GB RAM) using `cargo run --release --example bench_fovea`:

| Operation | Time | Notes |
|---|---:|---|
| Scan directory (2,000 files) | **2.73 ms** | Metadata-only scan |
| Natural sort (2,000 files) | **1.71 ms** | Zero-dependency comparator |
| Decode 4K JPEG (3840 × 2160) | **24.22 ms** | 31.6 MB raw RGBA8 |
| Decode 4K WebP (3840 × 2160) | **37.36 ms** | 31.6 MB raw RGBA8 |
| Decode 4K PNG (3840 × 2160) | **41.32 ms** | 31.6 MB raw RGBA8 |
| Thumbnail 192px (from 4K JPEG) | **39.98 ms** | Cached to disk thereafter |
| Parallel 4K color adjust (`rayon`) | **57.21 ms** | Brightness + contrast + saturation |
| Release binary size | **~9.4 MB** | Standalone `fovea.exe`, stripped + thin LTO |
| Typical working set RAM | **81–137 MB** | Bounded LRU cache + thumbnails |

See [docs/BENCHMARKS.md](docs/BENCHMARKS.md) for full details and reproduction steps.

---

## Technology Stack & Architecture

- **Language**: Rust (2024 edition)
- **GUI & Rendering**: `eframe` / `egui` (`glow` OpenGL backend) — single native binary, low memory overhead, direct GPU textures, custom geometric vector icon set (`src/ui/icons.rs`).
- **Decoding**: `image` 0.25 (pure-Rust decoders), `resvg` 0.45 (SVG), `kamadak-exif` 0.6 (EXIF metadata).
- **Concurrency**: `crossbeam-channel` dedicated threads (primary decode, ±2 preload, scanner, thumbnail pool) + `rayon` parallel pixel adjustments.
- **Desktop Integration**: `rfd` (native dialogs), `arboard` (clipboard), `trash` (Recycle Bin), `dirs` (config/cache paths), `serde`/`serde_json` (atomic persistence).

Read the full framework comparison and concurrency diagram in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) and design tokens in [docs/DESIGN_SYSTEM.md](docs/DESIGN_SYSTEM.md).

---

## Installation

### Windows (Portable Release)
1. Download `fovea-v1.0.0-windows-x86_64.zip` from the [Releases](https://github.com/FidaaYl/fovea/releases) page.
2. Extract the archive to any folder.
3. Run `fovea.exe` — no installer or runtime dependencies required.
4. Optionally right-click any image → **Open with → Choose another app** and select `fovea.exe` to associate image files.

### Build from Source

```bash
git clone https://github.com/FidaaYl/fovea.git
cd fovea
cargo build --release
```

The optimized binary is written to `target/release/fovea.exe` (or `target/release/fovea` on Linux/macOS).

#### Linux System Dependencies
```bash
sudo apt-get install libxkbcommon-dev libwayland-dev libgl1-mesa-dev libgtk-3-dev
```

---

## Usage & CLI Flags

```bash
fovea [path]                   # Open an image file or directory
fovea photo.jpg --panel info   # Launch with Info & EXIF panel open
fovea gallery/ --theme light   # Launch in Gallery Paper light theme
fovea photo.jpg --fullscreen   # Launch straight into fullscreen mode
fovea --settings               # Launch with Settings & Shortcuts modal
fovea photo.jpg --no-filmstrip # Hide the bottom thumbnail strip
```

---

## Keyboard Shortcuts

All shortcuts can be remapped inside **Settings → Keyboard Shortcuts**:

| Category | Action | Default Shortcut |
|---|---|---|
| **File** | Open Image | `Ctrl+O` |
| | Open Folder | `Ctrl+Shift+O` |
| | Save As / Export | `Ctrl+S` |
| **Navigation** | Previous / Next Image | `←` / `→` |
| | First / Last Image | `Home` / `End` |
| | Random Image | `X` |
| | Toggle Slideshow | `Space` |
| **View** | Zoom In / Out | `+` / `-` |
| | Fit to Window / 100% / Fill | `0` / `1` / `2` |
| | Toggle Fullscreen | `F11` (`Esc` exits) |
| | Toggle Borderless Window | `Ctrl+B` |
| **Interface** | Toggle Filmstrip | `T` |
| | Toggle Info & EXIF Panel | `I` |
| | Toggle Adjust & Export Panel | `E` |
| | Search Files | `Ctrl+F` |
| | Cycle Theme | `Ctrl+L` |
| | Keyboard Shortcuts Help | `F1` |
| **Edit** | Rotate Right / Left 90° | `R` / `Shift+R` |
| | Flip Horizontal / Vertical | `H` / `V` |
| **Organize** | Toggle Favorite | `F` |
| | Copy Image / Copy Path | `Ctrl+C` / `Ctrl+Shift+C` |
| | Open in Explorer | `Ctrl+Shift+E` |
| | Rename / Delete | `F2` / `Delete` |

---

## Project Structure

```text
fovea/
├── assets/          # Brand logo SVG, multi-res Windows ICO, PNG icons, .rc version info
├── docs/            # Architecture, benchmarks, and design system documentation
├── examples/        # Core benchmark harness (bench_fovea.rs)
├── screenshots/     # Real framebuffer screenshots & walkthrough GIF
├── scripts/         # Portable Windows ZIP packager & capture helpers
├── src/
│   ├── config/      # Settings persistence & customizable shortcuts
│   ├── core/        # Formats, decoder, EXIF, scanner, LRU cache, thumbnails, editor, file ops, workers
│   └── ui/          # Theme tokens, vector icons, toolbar, canvas, filmstrip, panels, modals, toasts
├── tests/           # 29 integration tests across 7 modules
├── build.rs         # Embeds Windows icon & version metadata via windres
├── CHANGELOG.md
├── CONTRIBUTING.md
└── LICENSE          # MIT
```

---

## Quality Assurance

```bash
cargo fmt --check
cargo clippy --lib -- -D warnings
cargo test
cargo build --release
```

All 29 integration tests pass across format detection, natural sorting and filtering, byte-budgeted LRU caching, non-destructive editing and multi-format export round-trips, SVG decoding, corrupted file safety, filename validation, file operations, EXIF/metadata helpers, and settings persistence.

---

## Roadmap

- Optional native Windows WIC / codec integration for HEIC and AVIF decoding
- Side-by-side image comparison mode (A/B split view)
- Histogram overlay in the Adjust & Export panel
- Tagging and multi-folder smart collections
- Prebuilt Linux AppImage and macOS `.dmg` release workflows

---

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request.

## License

Released under the [MIT License](LICENSE). Copyright © 2026 [FidaaYl](https://github.com/FidaaYl).
