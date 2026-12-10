# Annotation Tools

**English** | [简体中文](zh-CN/annotation-tools.md)

After dragging out a capture region, Mini Shot displays the drawing toolbar, finish actions bar, and active tool property bar.

Hovering over toolbar buttons reveals tooltips with localized names and current shortcuts.

## Tool List

All default keys below can be customized in **Settings → General / Shortcuts** or `[keys]` in `config.toml` (see [Shortcuts](shortcuts.md)).

| Tool | Default Key | Config ID | Purpose |
| --- | --- | --- | --- |
| Selection | `S` | `selection` | Move and resize the capture boundary |
| Pick | `V` | `pick` | Select, move, scale, rotate, and delete annotations |
| Pen | `P` | `pen` | Freehand drawing |
| Arrow | `A` | `arrow` | Straight, solid-head, or open arrows with bendable control points |
| Rectangle | `R` | `rectangle` | Stroked or filled rectangle with adjustable corner radius and optional shadow |
| Text | `T` | `text` | Multi-line text with font search, size, bold, italic, and optional background |
| Filter (Redact) | `M`, `X` | `redact` | Pixelate, blur, grayscale, invert, brighten, or focus mask |

## Tool Behavior

- **Pen (`P`)**: Smooth freehand strokes; adjust color, width (`[` / `]` or scroll wheel), and opacity.
- **Arrow (`A`)**: Hold `Shift` to snap direction to 45° increments. Supports straight, solid triangle, and open heads, pointed or rounded tail, and double-headed toggle. Double-click a path with the Pick tool (`V`) to insert bend control points (`Delete` removes a selected control point).
- **Rectangle (`R`)**: Hold `Shift` while dragging for a square. Supports stroke width, corner radius, fill toggle, and subtle shadow toggle.
- **Text (`T`)**: Click to start typing inline with native IME support (Wayland text-input-v3, X11 XIM, Windows IME). Press `Enter` for newline; `Escape`, `Ctrl+Enter`, or clicking outside commits text. To edit existing text, select it with Pick (`V`) and click Edit in the property bar.
- **Filter / Redact (`M`, `X`)**: Samples pixels directly from the captured image before other annotations. Modes:
  - `pixelate` (mosaic blocks)
  - `blur`
  - `grayscale`
  - `invert`
  - `brighten`
  - `focus` (rectangular focus mask, dimming outside)
  - `focus_ellipse` (elliptical focus mask, dimming outside)
  Strength ranges from `4` to `48` (default `14`).

## Editing Annotations

Switch to **Pick (`V`)** (or right-click to cancel active drawing and return to Pick):

| Action | Control |
| --- | --- |
| Move | Drag annotation |
| Scale | Drag corner/edge handles (`Ctrl` preserves aspect ratio) |
| Rotate | Drag rotation handle (`Shift` snaps to 45° increments) |
| Multi-select | Drag marquee box around annotations, or `Ctrl+A` |
| Delete | Click handle close button, or press `Delete` / `Backspace` |
| Style edits | Property bar updates all currently selected annotations |
| Undo / Redo | `Ctrl+Z` / `Ctrl+Shift+Z` or `Ctrl+Y` |

## Stroke Width, Color & Canvas

- `[` / `]` (or scroll wheel while using a drawing tool) adjusts width, strength, or text size.
- The color popover provides palette swatches, recent colors, hex input, and opacity slider.
- Tool settings (color, width, style, font) persist across sessions under `[tools.*]`.
