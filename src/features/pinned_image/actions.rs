//! 【贴图】【图像交接】保存使用统一原生文件选择器

use crate::AppResult;

/// 【贴图】【另存为】以原始 png 打开统一对话框；返回保存、取消或失败结果
pub fn save(png: Vec<u8>, density: f32) -> AppResult {
    let path = crate::features::save_as::initial_path(None)?;
    let mut snapshot = crate::features::save_as::Snapshot::new(png, density, String::new())?;
    snapshot.record_history = false;
    match crate::features::save_as::run(snapshot, &path)? {
        crate::features::save_as::Outcome::Saved(saved) => {
            crate::features::save_as::remember_dir(&saved, None);
            Ok(())
        }
        crate::features::save_as::Outcome::Failed(error) => Err(error.into()),
        _ => Ok(()),
    }
}
