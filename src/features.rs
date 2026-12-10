//! 【功能模块】【入口】按业务组织独立窗口与应用功能

pub mod annotation_selection;
pub mod annotation_style;
pub mod arrow;
pub(crate) mod autostart;
pub mod desktop;
pub mod filter;
pub mod line;
pub mod pinned_image;
pub mod save_as;
pub mod selection_size;
pub mod settings;
pub mod shape;
#[cfg(target_os = "linux")]
pub(crate) mod single_instance;
#[cfg(target_os = "windows")]
#[path = "features/single_instance/windows.rs"]
pub(crate) mod single_instance;
pub mod text;
pub mod text_storage;
