# Fovea Architecture

## Technology Selection

Before writing code, five Rust desktop UI stacks were evaluated against Fovea's goals (fast startup, low memory footprint, smooth GPU image rendering, clean creative-tool UX, zero runtime dependencies, and cross-platform portability):

| Stack | Startup & Size | Image Rendering | UI Customization | Packaging | Decision |
|---|---|---|---|---|---|
| **`eframe` / `egui` (`glow`)** | Fast, small standalone `.exe` | Direct GPU `TextureHandle`, bilinear/nearest, smooth cursor-centered zoom & crop overlays | Complete control over tokens, custom vector icons, virtualized strips, panels | Single native binary, zero external runtime | **Selected** |
| `iced` | Fast | Good (`wgpu`) | Higher-level image widgets make low-latency custom pan/crop overlays heavier | Good | Runner-up |
| `Slint` | Very fast | Strong for static/embedded UI | Less suited to dynamic editing canvases & large virtualized filmstrips | Good | Rejected |
| `Tauri` | Slower, WebView2 runtime | Copies large bitmaps over IPC/protocol | Easy CSS, higher RAM footprint | Requires WebView2 | Rejected |
| `winit` + `wgpu` (raw) | Fastest | Total control | Must build full UI toolkit, text layout, accessibility from scratch | Smallest | Overkill |

## Module Layout

```
src/
├── main.rs            # Entry point, CLI flag parsing, embedded app icon, viewport bootstrap
├── lib.rs             # Public library exports for integration tests and benchmarks
├── app.rs             # FoveaApp orchestrator implementing eframe::App
├── error.rs           # Structured FoveaError enum and FoveaResult alias
├── models.rs          # Shared domain models (ImageEntry, ImageMetadata, EditAdjustments, etc.)
├── config/
│   ├── settings.rs    # Atomic JSON persistence, window geometry, recents, favorites
│   └── shortcuts.rs   # Configurable ShortcutAction <-> KeyBinding map
├── core/
│   ├── formats.rs     # Supported extensions, filter grouping, ExportFormat, size formatting
│   ├── decoder.rs     # Multi-format decode, EXIF orientation, resvg SVG, animated GIF/WebP
│   ├── metadata.rs    # EXIF extraction (kamadak-exif) and image attribute labels
│   ├── scanner.rs     # Lightweight directory scanning, natural alphanumeric sort, filtering
│   ├── cache.rs       # Byte-budgeted LRU decoded image cache + neighbor preload strategy
│   ├── thumbnails.rs  # Bounded background thumbnail pool + persistent PNG disk cache
│   ├── editor.rs      # Non-destructive rotate/flip/crop + rayon color filter + export
│   ├── file_ops.rs    # Rename, Recycle Bin/delete, copy, move, clipboard, Explorer reveal
│   └── workers.rs     # Dedicated primary decode, preload, and scan worker threads
└── ui/
    ├── theme.rs       # Obsidian Studio & Gallery Paper tokens + Windows theme detection
    ├── icons.rs       # Custom geometric vector icon renderer (DPI-independent)
    ├── toolbar.rs     # Compact 40px top toolbar
    ├── canvas.rs      # Central image viewport, zoom/pan, checkerboard, crop, empty/error states
    ├── filmstrip.rs   # Virtualized horizontal thumbnail strip & library filter bar
    ├── inspector.rs   # Collapsible file info & EXIF panel
    ├── editor_panel.rs# Collapsible non-destructive adjustment & export panel
    ├── statusbar.rs   # Compact 24px bottom telemetry bar
    ├── context_menu.rs# Right-click menu with shortcut hints
    ├── modals.rs      # Rename, delete confirm, settings/shortcuts, and about modals
    └── notifications.rs# Non-intrusive toast stack
```

## Concurrency Model

The UI thread never performs disk I/O for image decoding, directory scanning, or thumbnail generation:

```
┌──────────────────┐   crossbeam_channel   ┌────────────────────────┐
│                  │ ────────────────────▶ │ fovea-decode-primary   │ (high priority active image)
│    UI Thread     │ ────────────────────▶ │ fovea-decode-preload   │ (adjacent ±2 neighbor preload)
│  (egui / eframe) │ ────────────────────▶ │ fovea-scanner          │ (fast read_dir metadata only)
│                  │ ────────────────────▶ │ fovea-thumb-0..N       │ (192px + persistent disk cache)
└──────────────────┘ ◀──────────────────── └────────────────────────┘
```

- **Generation tokens** discard stale decode results automatically when the user navigates rapidly.
- **Byte-budgeted LRU cache** enforces a user-configurable RAM ceiling (default 256 MB) while pinning the currently viewed image.
- **Virtualized filmstrip** only submits thumbnail requests and issues draw calls for items visible inside the current scroll viewport (plus a small lookahead window).

## Safety & Error Handling

- Decompression-bomb limits guard decoder allocations (`MAX_DECODE_PIXELS = 160 MP`, `max_alloc = 768 MB`).
- Images larger than GPU texture limits (`MAX_TEXTURE_DIM = 8192`) are smoothly downsampled for display while preserving original resolution in metadata.
- Settings save atomically via temp file + rename.
- Non-destructive edits never overwrite original files; Save As always prompts for a destination.
