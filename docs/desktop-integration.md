# Desktop Integration & Tray

**English** | [简体中文](zh-CN/desktop-integration.md)

## Background Daemon (`--background`)

Run `mini-shot --background` to keep Mini Shot active with a system tray icon and global hotkeys:

```sh
mini-shot --background
```

If another background instance is already running, desktop single-instance checks reuse it rather than starting duplicate tray icons.

### Tray Menu Actions

Right-clicking the tray icon opens:

- **Capture**: Start interactive region capture
- **Fullscreen Capture**: Capture fullscreen directly
- **Pin Clipboard**: Float clipboard image as a pinned window
- **Delayed Capture**: Countdown submenu with `1s`, `3s`, `5s`, `10s`, `30s`, plus **Cancel Delayed Capture** while a timer is active
- **Settings**: Open the Settings window
- **Quit**: Exit the background process

Left-clicking the tray icon triggers interactive capture.

## Global Shortcuts

Global shortcuts work when `tray_enabled` / `shortcuts_enabled` are active under `[desktop]`:

- **Linux Wayland**: Uses the XDG Desktop GlobalShortcuts portal when supported by the compositor.
- **Linux X11 / Windows**: Registers native global hotkeys directly.

Change bindings in **Settings → General** by clicking a shortcut box and pressing your desired key combination directly.

## Autostart

Enable **Autostart** in **Settings → General** (or `[desktop] autostart = true`):

- **Linux**: Writes `$XDG_CONFIG_HOME/autostart/mini-shot.desktop` launching `mini-shot --background`.
- **Windows**: Configures per-user startup registration for `mini-shot.exe --background`.

## Wayland Overlay Window Type

Under `[capture]`, `wayland_layer_shell` controls whether the capture overlay uses `wlr-layer-shell` (`true`, default on wlroots/niri/KDE when available) or falls back to a standard `xdg-shell` window (`false`, or `--xdg-window`).
