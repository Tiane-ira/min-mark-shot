# Platform Support

**English** | [简体中文](zh-CN/platform-support.md)

Mini Shot selects capture, overlay, clipboard, and input-method implementations based on the active display session.

> [!NOTE]
> macOS (ARM) is currently not supported.

## Summary Matrix

| Environment | Screen Capture | Overlay Surface | Clipboard |
| --- | --- | --- | --- |
| wlroots / niri / Sway | `ext-image-copy-capture`, `wlr-screencopy`, portal fallback | `layer-shell` or `xdg-shell` | `ext-data-control` / `wlr-data-control` |
| KDE Plasma (Wayland) | KWin `ScreenShot2`, or portal fallback (`kde_kwin_screenshot = false`) | `layer-shell` or `xdg-shell` | Data control protocol / Xwayland |
| GNOME (Wayland) | XDG ScreenCast portal + PipeWire | `xdg-shell` | Xwayland clipboard bridge |
| X11 | `XGetImage`, RandR, XFixes cursor | Native X11 window | `CLIPBOARD` & `PRIMARY` |
| Windows (`x86_64`) | Win32 GDI | Native Win32 window | System clipboard (`PNG`, `DIBV5`, text) |

On Linux, the active Wayland session always prefers Wayland protocols even when `DISPLAY` is set. Override manually via `MINI_SHOT_BACKEND` and `MINI_SHOT_CAPTURE` if needed (see [Configuration](configuration.md)).

## Text Input & Save Dialogs

- **Input methods (IME)**: Supported via `text-input-v3` on Wayland, `XIM` on X11, and native IME on Windows.
- **Save As dialogs**: Uses `org.freedesktop.portal.FileChooser` on Linux and native `IFileSaveDialog` on Windows.

## Environment Notes

- **niri**: `-w` captures the active window via niri's screenshot action (writes to clipboard; combine with `-t c`, e.g., `mini-shot -w -t c`).
- **KDE Wayland**: Uses KWin's `ScreenShot2` protocol by default; portal tokens are persisted when portal fallback is used.
- **GNOME Wayland**: Uses XDG ScreenCast portal (remembers portal restore token across sessions); pinned always-on-top and tray icons depend on compositor / shell support.
- **X11**: Uses physical pixels directly and native `_NET_WM_STATE_ABOVE` for pinned windows.
- **Windows**: Ships prebuilt as portable `mini-shot-windows-x86_64.zip` with native GDI capture, DWM borders, Win32 overlay/settings/pin windows, tray icon, and global hotkeys.

## Reporting Platform Bugs

Include diagnostic output when filing an issue:

```sh
mini-shot --version
mini-shot --list-displays
mini-shot --debug-log /tmp/mini-shot.log
```
