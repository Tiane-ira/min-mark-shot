# Keyboard Shortcuts

**English** | [简体中文](zh-CN/shortcuts.md)

Default key bindings inside the capture overlay. Global shortcuts that launch a capture are configured separately under `[desktop]` / **Settings → General**.

## Finish & Editor Actions

| Action | Default Key | Config Key |
| --- | --- | --- |
| Accept (default action) | `Return` | `accept` |
| Copy to clipboard | `Ctrl+C` | `copy` |
| Save | `Ctrl+S` | `save` |
| Save As | `Ctrl+Alt+S` | `save_as` |
| Pin on screen | `Ctrl+P` | `pin` |
| Open Settings | `Ctrl+,` | `settings` |
| Cancel | `Escape` | `cancel` |
| Undo | `Ctrl+Z` | `undo` |
| Redo | `Ctrl+Shift+Z`, `Ctrl+Y` | `redo` |
| Select all annotations | `Ctrl+A` | `select_all` |
| Delete selected annotations | `Delete`, `Backspace` | `delete` |
| Toggle toolbar & panels | `Space` | `toggle_ui` |
| Toggle pointer magnifier | `Shift+M` | `toggle_magnifier` |
| Toggle light/dark theme | `Ctrl+Shift+L` | `toggle_theme` |
| Increase width / size | `]` | `size_up` |
| Decrease width / size | `[` | `size_down` |

Actions available without a default key binding (configurable under `[keys]`):
`clear_annotations`, `toggle_scope`, `toggle_toolbar_layout`.

## Annotation Tools

| Tool | Default Key | Config Key |
| --- | --- | --- |
| Selection | `S` | `tool_selection` |
| Pick / Transform | `V` | `tool_pick` |
| Text | `T` | `tool_text` |
| Pen | `P` | `tool_pen` |
| Arrow | `A` | `tool_arrow` |
| Rectangle | `R` | `tool_rectangle` |
| Filter / Redact | `M`, `X` | `tool_redact` |

## Selection Nudge & Resize

| Action | Default Key | Config Key |
| --- | --- | --- |
| Move 1 px | Arrow keys | `move_left`, `move_right`, `move_up`, `move_down` |
| Move 10 px | `Shift` + Arrow keys | `move_*_fast` |
| Resize 1 px | `Alt` + Arrow keys | `resize_left`, `resize_right`, `resize_up`, `resize_down` |
| Resize 10 px | `Alt+Shift` + Arrow keys | `resize_*_fast` |

Step sizes come from `[selection] nudge` (`1`) and `nudge_fast` (`10`).

## Modifier Keys While Editing

| Modifier | Behavior |
| --- | --- |
| `Shift` | Constrain rectangle to square; snap arrow & rotation to 45° |
| `Ctrl` | Preserve aspect ratio while scaling annotations |
| Double-click | Perform `[capture] double_click_action` inside selection (`copy` by default) |

## Rebinding Keys

- **Global shortcuts (Settings UI)**: Open Settings (tray right-click → **Settings**, toolbar **Settings** button, or `mini-shot --settings`). Under **General**, click a shortcut pill and press the desired key combination directly to record it via interactive key capture (`Escape` cancels recording, `Backspace`/`Delete` clears).
- **Editor shortcuts (`config.toml`)**: Edit `[keys]` directly with a key string, array of key strings, or `[]` to unbind:

```toml
[keys]
copy = "Ctrl+C"
redo = ["Ctrl+Shift+Z", "Ctrl+Y"]
clear_annotations = []
```
