# 配置与设置界面

[English](../configuration.md) | **简体中文**

## 配置文件路径

- **Linux**：`$XDG_CONFIG_HOME/mini-shot/config.toml`（默认 `~/.config/mini-shot/config.toml`）
- **Windows**：`%APPDATA%\mini-shot\config.toml`

可通过环境变量 `MINI_SHOT_CONFIG_DIR` 覆盖配置目录，或使用 `--config <PATH>` 指定单个配置文件。

打印完整默认配置模板：

```sh
mini-shot --print-default-config
```

## 图形化设置窗口

可通过以下三种方式打开设置窗口：

- 右键点击系统托盘图标 → **设置**
- 点击截图工具栏中的**设置**按钮（或在截图界面按 `Ctrl+,`）
- 执行命令行 `mini-shot --settings`

界面中的修改会直接写回 `config.toml`，包含三个分页：

- **常规**：主题模式（跟随系统、浅色、深色）、界面语言、开机自启、启用托盘图标、启用全局快捷键，以及基于按键捕捉录入的全局截屏与活动窗口快捷键（Linux）。
- **截图与保存**：冻结范围（全部显示器 / 光标所在显示器）、截图时隐藏自身窗口、包含光标、选区双击动作、工具栏位置与图标/字号、默认保存目录、文件名模板、月份格式，以及记住上次另存为目录。
- **贴图与通知**：贴图始终置顶、剪贴板图片缩放比例、贴图边框开关与线宽、桌面通知开关及缩略图预览。

## `config.toml` 主要配置节

- `[ui]`：`language`、`max_fps`
- `[desktop]`：`tray_enabled`、`shortcuts_enabled`、`screenshot_shortcut`、`active_window_shortcut`（Linux）、`autostart`
- `[general]`：`confirm_exit`、`auto_accept`
- `[capture]`：`freeze_scope`、`hide_own_windows`、`include_cursor`、`double_click_action`、`remember_selection`、`snap_to_windows`、`window_snap_threshold`、`wayland_layer_shell`、`kde_kwin_screenshot`、`portal_restore_token`
- `[startup]`：`default_tool`、`fullscreen_default_tool`、`initial_color`
- `[save]`：`directory`、`filename_format`、`month_format`、`remember_last_dir`（文件名模板支持 `%Y`、`%m`、`%M`、`%d`、`%H`、`%i`、`%S`）
- `[pinned]`：`always_on_top`、`clipboard_image_scale`、`border_enabled`、`border_width`
- `[notifications]`：`enabled`、`preview`、`duration_ms`
- `[theme]`：`mode`（`system`、`light`、`dark`）、主题强调色与遮罩透明度
- `[keys]`：编辑器操作与工具按键绑定（见[快捷键](shortcuts.md)）
- `[toolbar_layout]`、`[toolbar]`、`[settings_panel]`：工具栏布局、方向、尺寸以及显示开关
- `[color_picker]`、`[choice_picker]`、`[magnifier]`、`[selection]`、`[annotations.*]`、`[tools.*]`：选区、放大镜及各标注工具的默认参数
- `[toasts]`、`[input]`、`[log]`：提示气泡、输入参数与日志输出设置

## 环境变量

| 变量名 | 用途 |
| --- | --- |
| `MINI_SHOT_CONFIG_DIR` | 覆盖存放 `config.toml` 的配置目录 |
| `MINI_SHOT_BACKEND` | 在 Linux 上强制指定后端（`auto`、`wayland`、`x11`） |
| `MINI_SHOT_CAPTURE` | 在 Linux 上强制指定截图协议（`auto`、`kde`、`image-copy`、`screencopy`、`portal`、`x11`） |
| `MINI_SHOT_LANG` | 覆盖界面语言（如 `en`、`zh_CN`） |
| `MINI_SHOT_LOG` | 设置日志级别（`error`、`warn`、`info`、`debug`、`trace`） |
| `MINI_SHOT_LOG_DEPS` | 设为非空时同时输出依赖库日志 |
