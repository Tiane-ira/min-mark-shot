//! 【截图另存为】【图像快照】冻结最终 PNG，不把原图像素转换为预览尺寸

use std::{io, sync::Arc};

#[derive(Clone)]
pub struct Snapshot {
    pub png: Arc<Vec<u8>>,
    pub scale: f32,
    pub original: Option<Arc<Vec<u8>>>,
    pub search: String,
    pub(crate) record_history: bool,
}

impl Snapshot {
    /// 【截图另存为】【快照创建】校验并冻结 png 和 scale；返回共享快照，拒绝无效图像及比例
    pub fn new(png: Vec<u8>, scale: f32, search: String) -> io::Result<Self> {
        if !scale.is_finite() || scale <= 0.0 {
            return Err(io::Error::other("invalid screenshot scale"));
        }
        if !png.starts_with(b"\x89PNG\r\n\x1a\n") {
            return Err(io::Error::other("invalid screenshot PNG"));
        }
        Ok(Self {
            png: Arc::new(png),
            original: None,
            scale,
            search,
            record_history: false,
        })
    }

    pub(super) fn remember(&self) {}
}
