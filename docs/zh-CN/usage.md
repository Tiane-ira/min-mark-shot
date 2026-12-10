# 使用方式与命令行

[English](../usage.md) | **简体中文**

## 交互式截图

直接运行 `mini-shot`（或通过全局快捷键、系统托盘启动），程序会冻结屏幕画面并进入框选：

- **拖动鼠标**：框选需要截取的区域。
- **双击选区内部**：执行配置的默认双击动作（`double_click_action`，默认为 `copy` 复制）。
- **按 `Space`**：显示或隐藏工具栏与属性栏。
- **按 `Ctrl+,`** 或点击工具栏上的**设置**按钮：打开设置窗口。
- **按 `Escape`** 或在未绘制时右键：取消并退出。

选区拖动和边缘缩放期间支持微调快捷键：方向键移动选区，`Shift` / `Alt` 分别配合快速移动和调整尺寸。

## 捕获范围与辅助

- **全部显示器 / 光标所在显示器**：通过 `[capture] freeze_scope`（`"all-displays"` 或 `"cursor-screen"`）配置，或使用 `--all-outputs` / `-m <SPEC>` 指定。
- **窗口吸附**：通过 `[capture] snap_to_windows` 控制（默认开启）。
- **捕获光标**：使用 `--include-cursor` 或在设置中勾选包含鼠标光标。
- **指针放大镜**：按 `Shift+M` 切换开关，帮助对齐边缘。

## 完成动作与输出目标

完成选区及标注后，可通过动作工具栏或快捷键输出：

- **复制**（`Ctrl+C`）：写入系统剪贴板。
- **保存**（`Ctrl+S`）：按 `[save] directory` 与 `[save] filename_format` 自动保存。
- **另存为**（`Ctrl+Alt+S`）：打开系统原生文件保存对话框。
- **贴图**（`Ctrl+P`）：将选区作为无边框置顶浮窗固定在屏幕上。

命令行 `-t` / `--to` 支持的输出目标：

| 取值 | 说明 |
| --- | --- |
| `c` / `clipboard` | 复制到剪贴板 |
| `f` / `file` | 保存到配置目录或 `--output` 指定路径 |
| `a` / `save-as` | 弹出另存为对话框 |
| `p` / `pin` | 以桌面贴图打开 |

## 桌面贴图

- 在编辑界面按 `Ctrl+P`，或运行 `mini-shot --pin-clipboard` / `mini-shot --pin-image <FILE>` 创建贴图。
- 左键拖动移动位置，鼠标滚轮缩放尺寸，右键打开菜单（复制、另存为、置顶开关、关闭）。
- 贴图置顶、剪贴板缩放、边框与边框宽度可在 `[pinned]` 或**设置 → 贴图与通知**中配置。

## 命令行参数参考

| 参数 | 说明 |
| --- | --- |
| `-h`, `--help` | 显示命令行帮助并退出 |
| `-v`, `--version` | 显示版本号（`0.1.0`）并退出 |
| `--settings` | 打开图形化设置窗口 |
| `--background` | 在后台启动托盘图标并监听全局快捷键 |
| `--pin-image <FILE>` | 将指定图片文件贴图显示在屏幕最前 |
| `--pin-clipboard` | 将当前剪贴板中的图片贴图显示 |
| `--capture-to <PATH>` | 无界面直接截图并保存至指定路径 |
| `--list-displays` | 列出当前可用显示器的编号与名称 |
| `-m <SPEC>`, `--monitor <SPEC>` | 指定目标显示器（从 `1` 开始的编号、名称或 `cursor`） |
| `--display <N>` | 显示器编号别名 |
| `--all-outputs` | 同时截取全部显示器 |
| `-f`, `--fullscreen` | 默认全选目标显示器画面 |
| `-w` | 截取当前活动窗口 |
| `-r <X,YxWxH>` | 以像素坐标指定区域（如 `100,100x800x600`） |
| `-d <SEC>`, `--delay <SEC>` | 延时 `<SEC>` 秒后开始截图 |
| `--include-cursor` | 在截图中包含鼠标光标 |
| `--default-tool <TOOL>` | 指定初始工具（`selection`、`pick`、`pen`、`arrow`、`rectangle`、`text`、`redact`） |
| `--fullscreen-default-tool <TOOL>` | 使用 `-f` 时的初始工具 |
| `--default-color <HEX>` | 指定初始标注颜色（如 `#FF3B30`） |
| `--xdg-window` | 在 Wayland 上强制使用普通 xdg-shell 窗口而非 layer-shell |
| `-t <TARGET>`, `--to <TARGET>` | 非交互式执行输出目标 |
| `--output <FILE>` | 配合 `-t f` 指定保存文件路径 |
| `--output-name <NAME>` | 覆盖自动保存的文件名（不含扩展名） |
| `--config <PATH>` | 指定自定义 `config.toml` 路径 |
| `--print-default-config` | 打印内置默认 TOML 配置到标准输出 |
| `--debug`, `--no-debug` | 启用或强制关闭调试日志 |
| `--debug-log <FILE>` | 将调试日志写入指定文件 |
| `-s`, `--speed` | 使用非交互快速截图路径 |
| `-n`, `--nonotify` | 关闭截图完成提示与系统通知 |
