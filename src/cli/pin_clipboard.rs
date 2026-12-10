//! 【贴图】【剪贴板入口】仅将剪贴板中的图片交接到独立置顶窗口

#[cfg(target_os = "linux")]
const IMAGE_LIMIT: usize = 64 * 1024 * 1024;

#[cfg(target_os = "windows")]
fn read_clipboard_image() -> crate::AppResult<Vec<u8>> {
    crate::backend::clipboard::read_image_png()
        .map_err(|_| "clipboard does not contain an image".into())
}

#[cfg(target_os = "linux")]
fn read_clipboard_image() -> crate::AppResult<Vec<u8>> {
    use std::io::Read;
    use wl_clipboard_rs::paste::{ClipboardType, MimeType, Seat, get_contents};

    if crate::backend::x11::clipboard::use_x11().unwrap_or(false) {
        if let Ok(bytes) = crate::backend::x11::clipboard::read("image/png", false, IMAGE_LIMIT)
            && !bytes.is_empty()
        {
            return Ok(bytes);
        }
        return Err("clipboard does not contain an image".into());
    }

    for mime in ["image/png", "image/jpeg", "image/webp", "image/bmp"] {
        if let Ok((mut pipe, _)) =
            get_contents(ClipboardType::Regular, Seat::Unspecified, MimeType::Specific(mime))
        {
            let mut bytes = Vec::new();
            pipe.take(IMAGE_LIMIT as u64 + 1).read_to_end(&mut bytes)?;
            if bytes.len() > IMAGE_LIMIT {
                return Err("clipboard image exceeds limit".into());
            }
            if !bytes.is_empty() {
                if mime == "image/png" {
                    return Ok(bytes);
                }
                let decoded = image::load_from_memory(&bytes)?.into_rgba8();
                return Ok(crate::utils::encode_rgba(
                    decoded.as_raw(),
                    decoded.width(),
                    decoded.height(),
                ));
            }
        }
    }
    Err("clipboard does not contain an image".into())
}

/// 【贴图】【内容交接】无参数，读取剪贴板图片并启动置顶贴图窗口
pub(super) fn run() -> crate::AppResult {
    use crate::features::pinned_image::density::{self, Source};
    let png = read_clipboard_image()?;
    let dpr = density::embedded(&png);
    let scale = density::resolve(dpr, Source::ClipboardImage);
    crate::backend::pin::spawn(&png, scale)
}
