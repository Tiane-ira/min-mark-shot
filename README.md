# Mini Shot

**English** | [简体中文](README.zh-CN.md)

A lightweight native screenshot, annotation, and pin-on-top tool written in Rust for Linux (X11 / Wayland) and Windows.

No GPU UI runtime or external widget toolkit required — rendering runs directly via `tiny-skia` and `cosmic-text`.

## Features

- **Native screen capture** across Linux Wayland (wlroots/niri, KDE Plasma, GNOME portal), X11, and Windows
- **Focused annotation tools**: selection resize, pick/transform, freehand pen, arrow (straight, solid, open head, curved control points), rectangle (stroke, fill, rounded corners, optional shadow), text (with inline editing & native IME), and filters (pixelate, blur, grayscale, invert, brighten, focus)
- **Pin images on top** (`Ctrl+P`), or pin from file/clipboard (`--pin-image`, `--pin-clipboard`)
- **System tray & global hotkeys** (`--background`) with delayed capture (1s / 3s / 5s / 10s / 30s) and autostart support
- **Built-in Settings UI** accessible via tray menu, toolbar button (`Ctrl+,`), or `--settings`, with interactive key-capture shortcut binding
- **Scriptable CLI & TOML config** for headless capture (`--capture-to`), display targeting (`-m`, `-f`, `-w`, `-r`), and appearance customization

## Quick Start

```sh
mini-shot                               # Interactive capture
mini-shot -f -t c                       # Fullscreen to clipboard
mini-shot -w -t c                       # Active window to clipboard (or niri screenshot action)
mini-shot -m 1 -t f                     # Capture monitor 1 to file
mini-shot --capture-to out.png -r 100,100x800x600  # Headless region capture
mini-shot --pin-clipboard               # Pin clipboard image on screen
mini-shot --background                  # Run tray service and global shortcuts
mini-shot --settings                    # Open the Settings window
```

## Download & Build

### Prebuilt Releases

Download binaries from [Releases](https://github.com/Tiane-ira/min-mark-shot/releases):

- **Windows (`x86_64`)**: `mini-shot-windows-x86_64.zip`
- **Linux Debian / Ubuntu (`amd64` / `arm64`)**: `.deb` packages

> [!NOTE]
> macOS (ARM) is not supported yet.

### Build from Source

Requires Rust toolchain (`rust-toolchain.toml`, edition 2024).

On Debian / Ubuntu, install the native build dependencies first:

```sh
sudo apt-get update
sudo apt-get install -y --no-install-recommends \
  pkg-config clang libclang-dev libwayland-dev libxkbcommon-dev \
  libxkbcommon-x11-dev libxcb1-dev libpipewire-0.3-dev \
  libfontconfig-dev libfreetype-dev
```

Then build with Cargo:

```sh
git clone https://github.com/Tiane-ira/min-mark-shot.git
cd min-mark-shot
cargo build --release --locked
```

## Documentation

Full guides live under [docs/](docs/README.md) ([简体中文](docs/zh-CN/README.md)):

- [Usage & CLI](docs/usage.md)
- [Annotation Tools](docs/annotation-tools.md)
- [Keyboard Shortcuts](docs/shortcuts.md)
- [Configuration & Settings](docs/configuration.md)
- [Desktop Integration & Tray](docs/desktop-integration.md)
- [Platform Support](docs/platform-support.md)
- [Development Guide](docs/development.md)
- [Linux UI Fonts & Rendering](doc/ui-fonts.md)

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).

Bundled asset licenses:

- `assets/fonts/Inter-*.ttf`: [SIL Open Font License 1.1](assets/fonts/LICENSE-OFL.txt)
- `assets/fonts/MiniShotNumerals.otf`: [Font License](assets/fonts/LICENSE-NUMERALS.txt)
- `assets/icons/mini-shot/`: [Lucide ISC License](assets/icons/mini-shot/LICENSE)
