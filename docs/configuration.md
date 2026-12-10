# Configuration

**English** | [简体中文](zh-CN/configuration.md)

## Config File Location

- **Linux**: `$XDG_CONFIG_HOME/mini-shot/config.toml` (defaults to `~/.config/mini-shot/config.toml`)
- **Windows**: `%APPDATA%\mini-shot\config.toml`

Override the directory with `MINI_SHOT_CONFIG_DIR` or point directly to a file with `--config <PATH>`.

To inspect every option and its default value:

```sh
mini-shot --print-default-config
```

## Settings Window

Open the Settings window in any of three ways:

- Right-click the system tray icon → **Settings**
- Click the **Settings** button on the capture toolbar (or press `Ctrl+,`)
- Run `mini-shot --settings`

Settings changes are saved directly to `config.toml` and include three tabs:

- **General**: Theme (`system`, `light`, `dark`), Language, Autostart, Tray icon (`tray_enabled`), Global shortcuts (`shortcuts_enabled`), and interactive key-capture binding for global shortcuts.
- **Capture & Save**: Capture scope (`all-displays` or `cursor-screen`), Hide own windows during capture, Include cursor, Double-click action, Toolbar position and icon/font sizing, Save directory, Filename template, Month format, and Remember last Save As directory.
- **Pin & Notify**: Always on top (`pinned.always_on_top`), Clipboard image scale, Border enabled & width, Notifications enabled & preview.

## Key Sections in `config.toml`

- `[ui]`: `language`, `max_fps`
- `[desktop]`: `tray_enabled`, `shortcuts_enabled`, `screenshot_shortcut`, `active_window_shortcut` (Linux), `autostart`
- `[general]`: `confirm_exit`, `auto_accept`
- `[capture]`: `freeze_scope`, `hide_own_windows`, `include_cursor`, `double_click_action`, `remember_selection`, `snap_to_windows`, `window_snap_threshold`, `wayland_layer_shell`, `kde_kwin_screenshot`, `portal_restore_token`
- `[startup]`: `default_tool`, `fullscreen_default_tool`, `initial_color`
- `[save]`: `directory`, `filename_format`, `month_format`, `remember_last_dir` (`%Y`, `%m`, `%M` month name, `%d`, `%H`, `%i`, `%S`)
- `[pinned]`: `always_on_top`, `clipboard_image_scale`, `border_enabled`, `border_width`
- `[notifications]`: `enabled`, `preview`, `duration_ms`
- `[theme]`: `mode` (`system`, `light`, `dark`), accent colors, overlay mask opacity
- `[keys]`: Editor and tool shortcut bindings (see [Shortcuts](shortcuts.md))
- `[toolbar_layout]`, `[toolbar]`, `[settings_panel]`: Toolbar orientation, placement, sizing, and visible actions/tools
- `[color_picker]`, `[choice_picker]`, `[magnifier]`, `[selection]`, `[annotations.*]`, `[tools.*]`: Per-tool defaults, stroke width, font, shadow, and canvas options
- `[toasts]`, `[input]`, `[log]`: Toast duration, input debounce/thresholds, log file and debug settings

## Environment Variables

| Variable | Effect |
| --- | --- |
| `MINI_SHOT_CONFIG_DIR` | Override config directory containing `config.toml` |
| `MINI_SHOT_BACKEND` | Force backend (`auto`, `wayland`, `x11`) on Linux |
| `MINI_SHOT_CAPTURE` | Force Linux capture protocol (`auto`, `kde`, `image-copy`, `screencopy`, `portal`, `x11`) |
| `MINI_SHOT_LANG` | Override UI language (`en`, `zh_CN`, etc.) |
| `MINI_SHOT_LOG` | Set log level (`error`, `warn`, `info`, `debug`, `trace`) |
| `MINI_SHOT_LOG_DEPS` | Include third-party crate log records when set |
