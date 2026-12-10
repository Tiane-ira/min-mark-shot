//! 【Windows快捷截图】【待命入口】预热基础 UI 字体后阻塞在父进程管道，收到模式时才初始化一次性截图配置

use std::{
    ffi::OsString,
    io::{Read, Write},
};

pub(crate) const ARG: &str = "--capture-standby";

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    Capture = 0,
    Fullscreen = 1,
}

impl Mode {
    /// 【Windows快捷截图】【协议解码】按 byte 解码待命激活模式，非法值返回空值
    fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(Self::Capture),
            1 => Some(Self::Fullscreen),
            _ => None,
        }
    }

    /// 【Windows快捷截图】【入口参数】无参数，返回该待命模式对应的命令行入口参数
    fn argument(self) -> &'static str {
        match self {
            Self::Capture => "--capture",
            Self::Fullscreen => "--fullscreen",
        }
    }
}

/// 【Windows快捷截图】【待命执行】按 options 保留本次命令行覆盖，收到一字节截图模式后读取最新配置并运行，返回执行结果
pub(crate) fn run(options: crate::cli::arguments::Arguments) -> crate::AppResult {
    crate::utils::memory::configure();
    // 1. 【Windows快捷截图】【轻量预热】只加载内嵌 UI 字体，不扫描全部系统字体，实现瞬时唤醒
    let _ = crate::fonts::ui_system::new();
    std::io::stdout().write_all(b"\n")?;
    std::io::stdout().flush()?;
    let mut mode = [0];
    match std::io::stdin().read_exact(&mut mode) {
        Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(()),
        result => result?,
    }
    let Some(mode) = Mode::from_byte(mode[0]) else {
        return Err("invalid capture standby mode".into());
    };
    let mut arguments: Vec<OsString> = vec![mode.argument().into()];
    if let Some(path) = options.config {
        arguments.extend(["--config".into(), path.into_os_string()]);
    }
    if options.no_notify {
        arguments.push("--nonotify".into());
    }
    if let Some(enabled) = options.debug {
        arguments.push(if enabled { "--debug" } else { "--no-debug" }.into());
    }
    if let Some(path) = options.debug_log {
        arguments.extend(["--debug-log".into(), path.into_os_string()]);
    }
    if options.xdg_window {
        arguments.push("--xdg-window".into());
    }
    crate::cli::run(arguments)
}
