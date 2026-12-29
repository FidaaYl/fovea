# Fovea Benchmarks

All measurements below were captured directly on the reference Windows system using the compiled **release** binary (`opt-level = 3`, thin LTO, stripped symbols).

## Test Environment
- **OS**: Windows 10 (10.0.19045.0, x86_64)
- **CPU**: AMD Ryzen 5 5600GT with Radeon Graphics
- **RAM**: 16 GB
- **Rust Toolchain**: `rustc 1.100.1` (`stable-x86_64-pc-windows-gnu`)
- **Executable**: `target/release/fovea.exe` — **9.44 MB** standalone (zero external DLLs, no WebView2 runtime)

## Measured Results (`cargo run --release --example bench_fovea`)

| Operation | Measured Time | Output / Notes |
|---|---|---|
| Scan directory (2,000 files) | **2.73 ms** | Lightweight metadata-only scan |
| Natural alphanumeric sort (2,000 files) | **1.71 ms** | Zero-dependency comparator (`IMG_2` before `IMG_10`) |
| Decode 4K JPEG (3840 × 2160) | **24.22 ms** | 31.6 MB raw RGBA8 buffer |
| Decode 4K WebP (3840 × 2160) | **37.36 ms** | 31.6 MB raw RGBA8 buffer |
| Decode 4K PNG (3840 × 2160) | **41.32 ms** | 31.6 MB raw RGBA8 buffer |
| Generate 192px thumbnail from 4K JPEG | **39.98 ms** | Cached to disk after first pass |
| Generate 192px thumbnail from 4K PNG | **58.73 ms** | Cached to disk after first pass |
| Parallel 4K color adjust (`rayon`) | **57.21 ms** | Brightness + contrast + saturation on 8.3M pixels |

## Memory Footprint (Observed Release Runs)

| Scenario | Working Set (RAM) |
|---|---|
| Active viewer + filmstrip + preloaded neighbors | **~81–96 MB** |
| High-res photo + multiple full-res decoded cache entries | **~95–137 MB** |

Memory remains strictly bounded by Fovea's byte-budgeted LRU image cache (configurable 64–1024 MB, default 256 MB) and capped thumbnail cache (`MAX_MEMORY_THUMBNAILS = 600`).

## Reproducing Benchmarks

```bash
cargo run --release --example bench_fovea
```
