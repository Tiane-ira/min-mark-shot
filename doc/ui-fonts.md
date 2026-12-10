# Linux UI Fonts and Rendering

This document describes how Mini Shot resolves interface fonts and applies text rendering settings on Linux.

## Font Matching Rules

Mini Shot resolves UI fonts (for the Settings window, toasts, context menus, and toolbar tooltips) as follows:

1. **Fontconfig default sans-serif**: The application queries Fontconfig for the system default `sans-serif` family. This reflects Fontconfig rules rather than independent desktop environment UI settings unless those tools write to Fontconfig.
2. **Built-in fallback**: If Fontconfig does not return a usable sans-serif font, Mini Shot falls back to the bundled `Inter` font family so UI text stays legible.
3. **Independent annotation fonts**: The Text annotation tool uses its own font selection and export pipeline, so annotation text does not automatically follow the Fontconfig UI default.

## Rendering Parameters

On Linux, Mini Shot honors Fontconfig properties for the matched font weight and pixel size:

- **Antialias**: Smooths glyph outlines.
- **Hinting & Hintstyle**: Supports `none`, `slight`, `medium`, and `full`.
- **Autohint**: Follows Fontconfig's autohint preference.
- **RGBA subpixel layout**: Supports RGB, BGR, VRGB, and VBGR.
- **LCD filter**: Applies configured subpixel filtering.
- **Embedded bitmap**: Honors embedded bitmap preferences when enabled.

### Text on Translucent Surfaces

When rendering UI text on transparent or semi-transparent regions, Mini Shot uses grayscale antialiasing to prevent colored fringing caused by subpixel AA on alpha backgrounds.

## Reloading Fontconfig Changes

Mini Shot does not watch Fontconfig files dynamically at runtime. After editing Fontconfig rules or installing fonts:

1. Close any running Mini Shot capture or Settings window.
2. If running in background tray mode (`--background`), quit from the tray menu and start `mini-shot` again.
