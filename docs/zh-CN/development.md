# 开发说明

[English](../development.md) | **简体中文**

## 仓库结构

```text
src/
  main.rs, lib.rs, cli/  程序入口、CLI 参数解析与命令分发
  app/                   截图会话循环、帧节奏控制、工具栏与面板调度
  backend/               各平台后端实现：
    wayland/             Wayland 截图、覆盖层、设置窗口、贴图、剪贴板、输入法
    x11/                 X11 截图、覆盖层、设置窗口、剪贴板、XIM
    windows/             Win32 截图、覆盖层、设置窗口、贴图、剪贴板、IME
  config/                TOML 配置结构、默认配置模板与持久化读写
  editor/                编辑状态、撤销/重做历史、脏矩形追踪与图层缓存
  features/              核心功能模块：标注类型（箭头、滤镜、画笔、矩形、文字）、
                         桌面集成（托盘、全局热键）、自启、贴图、另存为、
                         选区尺寸条、设置窗口与单实例检测
  fonts/                 Fontconfig 匹配与文字工具字体枚举
  image_source/          多屏坐标合成与源图像管理
  keys/                  快捷键解析与按键匹配
  renderer/              纯软件像素渲染与最终图像导出合成
  tools/                 各标注工具交互状态机
  types/                 基础几何、屏幕帧与标注数据类型
  ui/                    工具栏、颜色/字体弹层、提示气泡、右键菜单、矢量图标
assets/                  内置字体（Inter、MiniShotNumerals）、SVG 图标与应用图标
packaging/
  desktop/               Linux `.desktop` 桌面入口文件
  cross/                 Linux x86_64 / aarch64 交叉编译 Dockerfile
Cross.toml               `cross` 交叉编译配置
tests/                   集成测试与图像/选区测试夹具
docs/、doc/              中英文使用与开发文档
.github/workflows/       GitHub Actions 发布流水线（Windows x86_64 与 Linux amd64/arm64）
```

## 架构概要

- **纯软件光栅渲染**：界面控件与标注使用 `tiny-skia` 和 `cosmic-text` 直接绘制到内存像素缓冲，不依赖桌面 GPU UI 框架。截图底图、选区遮罩与标注分层缓存，拖动选区或编辑标注时仅重绘脏矩形区域。
- **平台能力抽象**：`src/backend.rs` 与 `src/backend/window.rs` 定义了截图、覆盖层、普通窗口与剪贴板的统一 trait 接口，各平台分别原生实现。
- **单可执行文件多角色**：交互截图、贴图窗口、后台托盘常驻、Wayland 剪贴板服务以及设置窗口均由同一个 `mini-shot` 可执行文件通过子命令/参数拉起。
- **事件驱动**：无动画或交互时事件循环阻塞等待系统消息，避免空转占用资源。

## 构建与检查

常用本地检查与测试命令：

```sh
cargo fmt --all -- --check
cargo check --all-targets
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

构建 Release 版本：

```sh
cargo build --release --locked
```

在 Debian / Ubuntu 环境下编译前，请先安装 [README.zh-CN.md](../../README.zh-CN.md#从源码构建) 中列出的系统开发包。

## 交叉编译（Windows -> Linux）

仓库根目录的 [`Cross.toml`](../../Cross.toml) 与 [`packaging/cross/`](../../packaging/cross) 配置了基于 Ubuntu 24.04 容器的 Linux `x86_64` / `aarch64` 交叉编译环境（内置 `libpipewire-0.3-dev`、`libclang-dev`、`libwayland-dev`、`libxkbcommon-dev`、`libxkbcommon-x11-dev`、`libxcb1-dev`、`libfontconfig-dev`、`libfreetype-dev` 及 `qemu-user`）。

在 Windows 主机上启用 Docker Desktop 后，可执行：

```sh
# 一次性准备 Linux host 工具链与目标（Windows 主机需 --force-non-host）
rustup toolchain install stable-x86_64-unknown-linux-gnu --profile minimal --force-non-host
rustup target add --toolchain stable-x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu

# 检查 / 构建 / 测试 Linux x86_64
cross check --target x86_64-unknown-linux-gnu --locked
cross build --release --target x86_64-unknown-linux-gnu --locked
cross test --target x86_64-unknown-linux-gnu --locked

# 检查 / 构建 / 测试 Linux arm64 (aarch64)
cross check --target aarch64-unknown-linux-gnu --locked
cross build --release --target aarch64-unknown-linux-gnu --locked
cross test --target aarch64-unknown-linux-gnu --locked
```

## 发布流水线

推送版本标签（如 `v0.1.0`）会自动触发 [`.github/workflows/release.yml`](../../.github/workflows/release.yml)，构建并发布以下包：

- Windows `x86_64` 压缩包（`mini-shot-windows-x86_64.zip`）
- Linux Debian `amd64` `.deb` 安装包
- Linux Debian `arm64` `.deb` 安装包
