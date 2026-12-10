# Usage & CLI

**English** | [简体中文](zh-CN/usage.md)

## Interactive Capture

Run `mini-shot` with no arguments (or trigger your configured global shortcut / tray menu) to freeze the screen and select a capture area:

- **Drag** to draw a selection rectangle.
- **Double-click** inside the selection to run the configured `double_click_action` (`copy` by default).
- **Press `Space`** to toggle toolbar visibility.
- **Press `Ctrl+,`** or click the toolbar **Settings** button to open the Settings window.
- **Press `Escape`** or right-click to cancel.

While resizing or moving the selection, `[selection]` bounds, edge handles, and size readouts update smoothly; nudge with arrow keys (`Shift` / `Alt` for fast/resize steps).

## Capture Modes & Selection

- **All displays vs cursor display**: Controlled by `[capture] freeze_scope` (`"all-displays"` or `"cursor-screen"`), or `--all-outputs` / `-m <SPEC>`.
- **Window snapping**: Controlled by `[capture] snap_to_windows` (`true` by default) to assist selection alignment.
- **Cursor**: Include the pointer with `--include-cursor` or `[capture] include_cursor = true`.
- **Magnifier**: Toggle the pointer magnifier with `Shift+M` (or `[magnifier] enabled`).

## Finish Actions & Output Targets

After selecting a region and adding optional annotations:

- **Copy** (`Ctrl+C`): Copy flattened image to clipboard.
- **Save** (`Ctrl+S`): Save automatically using `[save] directory` and `[save] filename_format`.
- **Save As** (`Ctrl+Alt+S`): Open the native file save dialog.
- **Pin** (`Ctrl+P`): Float the cropped region in a borderless always-on-top window.

Non-interactive `-t` / `--to` targets:

| Value | Effect |
| --- | --- |
| `c` / `clipboard` | Copy to clipboard |
| `f` / `file` | Save to `[save]` directory or `--output` |
| `a` / `save-as` | Prompt with Save As dialog |
| `p` / `pin` | Pin capture on screen |

## Pinned Images

- Press `Ctrl+P` during capture or run `mini-shot --pin-clipboard` / `mini-shot --pin-image <FILE>`.
- Drag to move, scroll wheel to resize, right-click for actions (Copy, Save As, Always on Top toggle, Close).
- Border and always-on-top defaults are configured under `[pinned]` and in **Settings → Pin & Notify**.

## CLI Reference

| Option | Meaning |
| --- | --- |
| `-h`, `--help` | Show CLI help and exit |
| `-v`, `--version` | Show version (`0.1.0`) and exit |
| `--settings` | Open the Settings window |
| `--background` | Start tray icon and global shortcuts daemon |
| `--pin-image <FILE>` | Pin an image file on top |
| `--pin-clipboard` | Pin an image currently in the clipboard |
| `--capture-to <PATH>` | Capture headlessly directly to file |
| `--list-displays` | List detected displays with indices and names |
| `-m <SPEC>`, `--monitor <SPEC>` | Target display by `1`-based index, name, or `cursor` |
| `--display <N>` | Display index alias |
| `--all-outputs` | Capture across all displays |
| `-f`, `--fullscreen` | Preselect the full target area |
| `-w` | Capture active window |
| `-r <X,YxWxH>` | Select region in pixels (e.g. `100,100x800x600`) |
| `-d <SEC>`, `--delay <SEC>` | Delay capture by `<SEC>` seconds |
| `--include-cursor` | Include pointer cursor in capture |
| `--default-tool <TOOL>` | Initial annotation tool (`selection`, `pick`, `pen`, `arrow`, `rectangle`, `text`, `redact`) |
| `--fullscreen-default-tool <TOOL>` | Initial tool when started with `-f` |
| `--default-color <HEX>` | Initial annotation color (hex, e.g. `#FF3B30`) |
| `--xdg-window` | Use regular xdg-shell window on Wayland |
| `-t <TARGET>`, `--to <TARGET>` | Non-interactive output target |
| `--output <FILE>` | Output file path for `-t f` |
| `--output-name <NAME>` | Base filename override for auto-save |
| `--config <PATH>` | Use an alternate `config.toml` file |
| `--print-default-config` | Print built-in default TOML config to stdout |
| `--debug`, `--no-debug` | Enable or force-disable debug logging |
| `--debug-log <FILE>` | Write debug logs to `<FILE>` |
| `-s`, `--speed` | Use fast non-interactive path where applicable |
| `-n`, `--nonotify` | Suppress completion toast/desktop notifications |
