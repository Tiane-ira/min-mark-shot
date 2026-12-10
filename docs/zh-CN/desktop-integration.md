# 桌面集成与托盘

[English](../desktop-integration.md) | **简体中文**

## 后台常驻模式（`--background`）

通过以下命令启动后台托盘服务与全局快捷键监听：

```sh
mini-shot --background
```

若已有后台实例在运行，单实例检测会避免重复创建多个托盘图标。

### 托盘菜单功能

右键点击系统托盘图标包含以下菜单项：

- **截图**：启动交互式区域截图
- **全屏截图**：直接截取全屏
- **剪贴板贴图**：将剪贴板中的图片置顶贴图显示
- **延时截图**：子菜单支持 `1秒`、`3秒`、`5秒`、`10秒`、`30秒`，倒计时期间提供**取消延时截图**
- **设置**：打开图形化设置窗口
- **退出**：结束后台常驻进程

左键点击托盘图标默认直接触发区域截图。

## 全局快捷键

当 `[desktop]` 下开启 `shortcuts_enabled` 时：

- **Linux Wayland**：通过桌面的 GlobalShortcuts 门户注册快捷键。
- **Linux X11 / Windows**：直接向系统注册原生全局热键。

在**设置 → 常规**中点击对应热键位置，即可通过按键捕捉直接录入新组合键。

## 开机自启

在**设置 → 常规**中启用开机自启（或设置 `[desktop] autostart = true`）：

- **Linux**：在 `$XDG_CONFIG_HOME/autostart/mini-shot.desktop` 生成 `mini-shot --background` 启动项。
- **Windows**：为当前用户配置 `mini-shot.exe --background` 登录自启。

## Wayland 覆盖层窗口类型

`[capture] wayland_layer_shell` 控制在支持的 Wayland 合成器上默认使用 `wlr-layer-shell`（默认 `true`），或通过 `--xdg-window` / `wayland_layer_shell = false` 退回到普通 `xdg-shell` 窗口。
