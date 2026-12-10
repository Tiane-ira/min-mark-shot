// Shot delivery: pin, save, copy to clipboard, and stdout.

use std::path::Path;

use crate::app::render_final;
use crate::backend::initialize_clipboard;
use crate::backend::notify::{self, Notice};
use crate::editor::EditorState;
use crate::types::Outputs;
use crate::utils::{save_to_file, write_to_stdout};

pub async fn finish_capture(
    editor_state: &mut EditorState,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(path) = editor_state.saved_as.take() {
        // 1. 【截图另存为】【完成通知】只通知已经选定的目标，不能再次保存默认目录或执行预设复制
        notify::send(Notice::Saved(path)).await;
        return Ok(());
    }
    let Some(outputs) = editor_state.finish else {
        return Ok(());
    };
    let Some((png, _, scale)) = render_final(editor_state) else {
        return Ok(());
    };
    let combined = outputs | editor_state.to;
    let position = editor_state
        .selection
        .zone
        .map(|rect| (rect.left().round() as i32, rect.top().round() as i32));
    deliver_positioned(png, scale, combined, editor_state.output.as_deref(), position).await;
    Ok(())
}

/// 【截图】【完成交付】按 outputs 贴图、保存与复制；scale 为设备比例，dir 为输出目录
pub async fn deliver(png: Vec<u8>, scale: f32, outputs: Outputs, dir: Option<&Path>, _search: &str) {
    deliver_positioned(png, scale, outputs, dir, None).await;
}

/// 【截图】【定位交付】按 position 恢复贴图位置，执行贴图、标准输出、保存和剪贴板写入
async fn deliver_positioned(
    png: Vec<u8>,
    scale: f32,
    outputs: Outputs,
    dir: Option<&Path>,
    position: Option<(i32, i32)>,
) {
    // 1. 【截图】【显示比例】Windows 使用目标显示器 DPI，Linux 使用捕获比例
    let pin_scale = crate::backend::pin::display_scale(scale, position);
    if outputs.pin
        && let Err(e) = crate::backend::pin::spawn_at(&png, pin_scale, position, None)
    {
        log::error!("pin failed: {e}");
        notify::send(Notice::PinFailed(e.to_string())).await;
    }
    if outputs.stdout {
        to_stdout(&png, true).await;
    }
    let saved = if outputs.save {
        match save_to_file(&png, dir) {
            Ok(path) => Some(path),
            Err(e) => {
                log::error!("save failed: {e}");
                notify::send(Notice::SaveFailed(e.to_string())).await;
                None
            }
        }
    } else {
        None
    };
    if outputs.copy {
        // 2. 【截图】【剪贴板比例】把设备比例写入 PNG 文本块，贴图进程才能还原逻辑尺寸
        let clipboard_png =
            match crate::features::pinned_image::density::write_scale(&png, pin_scale) {
                Ok(png) => std::borrow::Cow::Owned(png),
                Err(error) => {
                    log::error!("【截图】【剪贴板比例】{error}");
                    std::borrow::Cow::Borrowed(png.as_slice())
                }
            };
        match initialize_clipboard().copy_image_to_clipboard(&clipboard_png) {
            Ok(()) => {
                let preview = saved.is_none().then_some(png.as_slice());
                notify::send(Notice::Copied(saved, preview)).await
            }
            Err(e) => {
                log::error!("copy failed: {e}");
                notify::send(Notice::CopyFailed(e.to_string())).await
            }
        }
    } else if outputs.save
        && let Some(path) = saved
    {
        notify::send(Notice::Saved(path)).await;
    }
}

pub(crate) async fn to_stdout(data: &[u8], binary: bool) {
    if let Err(e) = write_to_stdout(data, binary) {
        log::error!("can't write to stdout: {e}");
        notify::send(Notice::StdoutFailed(e.to_string())).await;
    }
}
