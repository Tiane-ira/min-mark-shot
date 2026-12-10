# 平台支持

[English](../platform-support.md) | **简体中文**

Mini Shot 根据当前运行环境的会话类型自动选择截图、覆盖层、剪贴板及输入法后端。

> [!NOTE]
> 目前暂不支持 macOS（ARM）。

## 后端能力对照

| 环境 | 截图采集 | 覆盖层窗口 | 剪贴板 |
| --- | --- | --- | --- |
| wlroots / niri / Sway | `ext-image-copy-capture`、`wlr-screencopy`，可回退门户 | `layer-shell` 或 `xdg-shell` | `ext-data-control` / `wlr-data-control` |
| KDE Plasma（Wayland） | KWin `ScreenShot2`（可设 `kde_kwin_screenshot = false` 走门户） | `layer-shell` 或 `xdg-shell` | 数据控制协议或 Xwayland |
| GNOME（Wayland） | XDG ScreenCast 门户 + PipeWire | `xdg-shell` | Xwayland 剪贴板桥接 |
| X11 | `XGetImage`、RandR、XFixes 光标 | 原生 X11 窗口 | `CLIPBOARD` 与 `PRIMARY` |
| Windows（`x86_64`） | Win32 GDI | 原生 Win32 窗口 | 系统剪贴板（`PNG`、`DIBV5`、文本） |

在 Linux 上，只要处于 Wayland 会话，即使存在 `DISPLAY` 环境变量也会优先走 Wayland 后端；需要调试切换时可通过 `MINI_SHOT_BACKEND` 和 `MINI_SHOT_CAPTURE` 覆盖（见[配置](configuration.md)）。

## 输入法与文件保存对话框

- **输入法支持**：Wayland 使用 `text-input-v3`，X11 使用 `XIM`，Windows 使用原生 IME。
- **另存为对话框**：Linux 调用 `org.freedesktop.portal.FileChooser` 门户，Windows 调用原生 `IFileSaveDialog`。

## 各环境说明

- **niri**：`-w` 通过 niri 原生截图动作捕获活动窗口（直接写入剪贴板，建议配合 `mini-shot -w -t c` 使用）。
- **KDE Wayland**：默认走 KWin `ScreenShot2`，或按需回退桌面门户并记住恢复令牌。
- **GNOME Wayland**：通过 ScreenCast 门户授权截图（自动保存恢复令牌）；贴图置顶与托盘图标依赖桌面本身或扩展支持。
- **X11**：按物理像素采集画面，贴图置顶使用 `_NET_WM_STATE_ABOVE`。
- **Windows**：发布 `mini-shot-windows-x86_64.zip` 便携包，原生实现 GDI 截屏、Win32 覆盖层/设置/贴图窗口、托盘与全局热键。

## 提交平台反馈

反馈系统或桌面兼容问题时，建议附带以下信息与日志：

```sh
mini-shot --version
mini-shot --list-displays
mini-shot --debug-log /tmp/mini-shot.log
```
