# Contributing to Fovea

Thank you for your interest in improving **Fovea**!

## Development Setup

### Prerequisites
- [Rust](https://rustup.rs/) stable toolchain (edition 2024, Rust 1.85+)
- Git
- On Linux: standard windowing/OpenGL dev headers (`libxkbcommon-dev`, `libwayland-dev`, `libgl1-mesa-dev`, `libgtk-3-dev`)
- On Windows: `x86_64-pc-windows-msvc` or `x86_64-pc-windows-gnu` (no external DLLs required)

### Common Commands
```bash
# Run in debug mode
cargo run

# Open a specific image or directory
cargo run -- path/to/image.png

# Run formatting, lints, and tests
cargo fmt --check
cargo clippy --all-targets
cargo test

# Run core performance benchmarks
cargo run --release --example bench_fovea

# Build optimized release binary
cargo build --release
```

## Architecture Guidelines

- Keep UI rendering strictly inside `src/ui/`.
- Put image decoding, caching, scanning, editing, metadata, and file operations inside `src/core/`.
- Emit `AppCommand` variants from UI widgets rather than mutating unrelated global state.
- Avoid `.unwrap()` in production code paths; return `FoveaResult<T>` with descriptive `FoveaError` variants.
- Follow the design tokens defined in `src/ui/theme.rs` and custom vector icons in `src/ui/icons.rs`.
- Add unit or integration tests in `tests/` for core logic changes.

## Pull Request Checklist

1. `cargo fmt --check` passes cleanly.
2. `cargo clippy --all-targets` reports no new warnings.
3. `cargo test` passes locally.
4. Changes are focused and documented where helpful.
5. Update `CHANGELOG.md` for user-visible features or fixes.

## License

By contributing, you agree that your contributions will be licensed under the [MIT License](LICENSE).
