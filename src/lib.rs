//! Linux Wayland/X11 与 Windows 原生轻量截图工具

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
compile_error!("mark-shot supports Linux Wayland and Windows");

pub mod app;
pub mod backend;
pub mod cli;
pub mod config;
pub mod editor;
pub mod features;
pub mod fonts;
pub mod image_source;
pub mod interaction;
pub mod keys;
pub mod logging;
pub mod profiler;
pub mod renderer;
pub mod theme;
pub mod tools;
pub mod types;
pub mod ui;
pub mod utils;

pub type AppResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
