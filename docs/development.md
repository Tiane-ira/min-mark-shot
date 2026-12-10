# Development Guide

**English** | [简体中文](zh-CN/development.md)

## Repository Structure

```text
src/
  main.rs, lib.rs, cli/  Binary entry point, CLI parsing, command dispatch
  app/                   Capture session loop, frame pacing, toolbar & panels
  backend/               Platform backends:
    wayland/             Wayland capture, overlay, window, pin, clipboard, text input
    x11/                 X11 capture, overlay, window, clipboard, XIM
    windows/             Win32 capture, overlay, window, pin, clipboard, IME
  config/                TOML config schema, default template, persistence
  editor/                Annotation state, undo/redo history, dirty rects, caches
  features/              Annotations (arrow, filter, line, shape, text),
                         desktop (tray, hotkeys), autostart, pinned_image,
                         save_as, selection_size, settings, single_instance
  fonts/                 Fontconfig integration & text font discovery
  image_source/          Monitor framing and image helpers
  keys/                  Shortcut parsing and key matching
  renderer/              Software pixel rendering and export compositing
  tools/                 Interactive tool state machines
  types/                 Shared geometry, monitor frame, and annotation primitives
  ui/                    Toolbar, color/font popovers, toasts, context menu, icons
assets/                  Bundled fonts (Inter, MiniShotNumerals), SVG icons, app icon
packaging/desktop/       Linux .desktop entry
tests/                   Integration tests and image/selection fixtures
docs/, doc/              User and developer documentation
.github/workflows/       CI release workflow (Windows x86_64 .zip, Linux amd64/arm64 .deb)
```

## Architecture Overview

- **Pure software rendering**: UI and annotations render with `tiny-skia` and `cosmic-text` into pixel buffers without GPU UI toolkits. Frozen backgrounds and active annotations layer separately so only dirty regions redraw during selection or editing.
- **Backend abstraction**: `src/backend.rs` and `src/backend/window.rs` define common capture, overlay, clipboard, and window traits implemented per platform.
- **Single binary**: Interactive capture, pinned image windows, background tray daemon, clipboard server daemon (Wayland), and the Settings UI all launch from the single `mini-shot` binary via internal arguments.
- **Event-driven loop**: Loops wait on OS/display events when idle rather than busy-polling.

## Build & Verification

Check the crate and run tests locally:

```sh
cargo fmt --all -- --check
cargo check --all-targets
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

Build the release binary:

```sh
cargo build --release --locked
```

On Debian / Ubuntu systems, ensure the system libraries listed in [README.md](../README.md#build-from-source) are installed before building.

## Release Workflow

Tagging a release (e.g. `v0.1.0`) triggers [`.github/workflows/release.yml`](../.github/workflows/release.yml), which builds:

- Windows `x86_64` portable archive (`mini-shot-windows-x86_64.zip`)
- Linux Debian `amd64` `.deb` package
- Linux Debian `arm64` `.deb` package
