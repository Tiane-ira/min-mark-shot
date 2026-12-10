//! 【原生贴图】【业务动作】菜单关闭后交付变换与输出

use super::*;
use crate::config::pinned_preferences::Preference;

impl Pin {
    /// 【原生贴图】【菜单动作】按action变换原图或交付输出，返回重绘或关闭
    pub(super) fn action(&mut self, action: PinAction) -> crate::AppResult<WindowAction> {
        self.action_with(action, crate::config::pinned_preferences::save)
    }

    /// 【原生贴图】【动作提交】按 action 执行业务，persist 保存菜单偏好，返回窗口动作或业务错误
    pub(super) fn action_with(
        &mut self,
        action: PinAction,
        persist: impl FnOnce(Preference, bool) -> std::io::Result<()>,
    ) -> crate::AppResult<WindowAction> {
        use crate::features::pinned_image::actions;
        if !self.enabled(action) {
            return Ok(WindowAction::None);
        }
        match action {
            PinAction::RotateLeft | PinAction::RotateRight => {
                let clockwise = action == PinAction::RotateRight;
                self.image.rotate(clockwise)?;
                self.feedback.rotated(clockwise);
            }
            PinAction::ZoomIn | PinAction::ZoomOut | PinAction::ResetSize => {
                let zoom = if action == PinAction::ResetSize {
                    1.0
                } else {
                    self.image.zoom
                        * if action == PinAction::ZoomIn {
                            1.18
                        } else {
                            1.0 / 1.18
                        }
                };
                self.image.scale(zoom);
                self.feedback.zoom(self.image.zoom);
            }
            PinAction::AlwaysOnTop => {
                let enabled = !self.image.always_on_top;
                persist(Preference::AlwaysOnTop, enabled)?;
                self.image.always_on_top = enabled;
                self.feedback.topmost(self.image.always_on_top);
            }
            PinAction::Copy => {
                let png = crate::features::pinned_image::density::with_dpr(
                    self.image.png()?,
                    self.image.density,
                );
                crate::backend::initialize_clipboard().copy_image_to_clipboard(&png)?;
                self.feedback.copied_image();
            }
            PinAction::SaveAs => actions::save(self.image.png()?, self.image.density)?,
            PinAction::Close => return Ok(WindowAction::Close),
        }
        Ok(WindowAction::Redraw)
    }

    /// 【原生贴图】【可用动作】按action返回可用状态
    pub(super) fn enabled(&self, action: PinAction) -> bool {
        menu::enabled(action, self.top_supported)
    }
}
