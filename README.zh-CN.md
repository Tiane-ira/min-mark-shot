# Mini Shot

[English](README.md) | **简体中文**

使用 Rust 编写的轻量级原生截图、标注与贴图工具，支持 Linux（X11 / Wayland）和 Windows。

界面与渲染完全基于软件光栅化（`tiny-skia` + `cosmic-text`），不依赖 GPU UI 运行时或第三方桌面控件库。

## 核心功能

- **多平台原生截图**：支持 Linux Wayland（wlroots/niri、KDE Plasma、GNOME 门户）、X11 与 Windows
- **常用标注工具**：选区调整、对象选择与变换、画笔、箭头（直箭头、实心三角、开口线条、控制点弯曲）、矩形（描边/填充、圆角、可选阴影）、文字（原位输入、原生输入法、字体/字号/样式）以及滤镜（像素化、模糊、灰度、反色、提亮、聚焦）
- **桌面贴图**：支持选区贴图（`Ctrl+P`）、指定图片贴图（`--pin-image`）和剪贴板贴图（`--pin-clipboard`）
- **托盘常驻与全局快捷键**：通过 `--background` 在后台驻留托盘图标，支持延时截图（1s / 3s / 5s / 10s / 30s）与开机自启
- **内置图形化设置窗口**：可通过托盘右键菜单、工具栏设置按钮（`Ctrl+,`）或 `--settings` 打开，快捷键支持交互式按键捕捉录入
- **命令行与 TOML 配置**：支持无界面命令行直出截图（`--capture-to`）、按显示器/区域/活动窗口截图以及完整 TOML 配置覆盖

## 快速开始

```sh
mini-shot                               # 启动交互式截图
mini-shot -f -t c                       # 截取全屏并复制到剪贴板
mini-shot -w -t c                       # 截取活动窗口并复制到剪贴板
mini-shot -m 1 -t f                     # 截取第 1 块显示器并保存为文件
mini-shot --capture-to out.png -r 100,100x800x600  # 无界面直接截取指定区域
mini-shot --pin-clipboard               # 将剪贴板中的图片贴到屏幕最前
mini-shot --background                  # 启动后台托盘与全局快捷键
mini-shot --settings                    # 打开设置窗口
```

## 下载与构建

### 预构建版本

可从 [Releases](https://github.com/Tiane-ira/min-mark-shot/releases) 获取发布包：

- **Windows（`x86_64`）**：`mini-shot-windows-x86_64.zip`
- **Linux Debian / Ubuntu（`amd64` / `arm64`）**：`.deb` 安装包

> [!NOTE]
> 暂不支持 macOS（ARM）。

### 从源码构建

需要匹配的 Rust 工具链（见 `rust-toolchain.toml`）。

在 Debian / Ubuntu 上先安装原生构建依赖：

```sh
sudo apt-get update
sudo apt-get install -y --no-install-recommends \
  pkg-config clang libclang-dev libwayland-dev libxkbcommon-dev \
  libxkbcommon-x11-dev libxcb1-dev libpipewire-0.3-dev \
  libfontconfig-dev libfreetype-dev
```

然后拉取代码并编译：

```sh
git clone https://github.com/Tiane-ira/min-mark-shot.git
cd min-mark-shot
cargo build --release --locked
```

## 文档导航

完整文档见 [docs/zh-CN/](docs/zh-CN/README.md)（[English](docs/README.md)）：

- [使用方式与命令行](docs/zh-CN/usage.md)
- [标注工具说明](docs/zh-CN/annotation-tools.md)
- [快捷键](docs/zh-CN/shortcuts.md)
- [配置与设置界面](docs/zh-CN/configuration.md)
- [桌面集成与托盘](docs/zh-CN/desktop-integration.md)
- [平台支持详情](docs/zh-CN/platform-support.md)
- [开发指南](docs/zh-CN/development.md)
- [Linux 界面字体与渲染说明](doc/zh-CN/ui-fonts.md)

## 开源许可

本项目采用 [MIT](LICENSE-MIT) 或 [Apache-2.0](LICENSE-APACHE) 双重许可。

内置资源许可：

- `assets/fonts/Inter-*.ttf`：[SIL Open Font License 1.1](assets/fonts/LICENSE-OFL.txt)
- `assets/fonts/MiniShotNumerals.otf`：[字体许可](assets/fonts/LICENSE-NUMERALS.txt)
- `assets/icons/mini-shot/`：[Lucide ISC License](assets/icons/mini-shot/LICENSE)
