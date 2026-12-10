//! 【贴图】【动作执行】菜单关闭后交付图像变换、输出和独立编辑任务

use super::runtime::{Pin, Shell};
use crate::{
    AppResult,
    features::pinned_image::{actions, menu::PinAction},
};
use smithay_client_toolkit::{
    compositor::Region,
    shell::wlr_layer::{KeyboardInteractivity, Layer},
};
use wayland_client::QueueHandle;

impl Pin {
    /// 【贴图】【模态保存】另存为期间降低置顶层级并关闭输入；返回保存结果，取消或失败后恢复原角色
    fn save_as(&mut self) -> AppResult {
        let png = self.image.png()?;
        let region = Region::new(&self.compositor)?;
        self.shell
            .surface()
            .set_input_region(Some(region.wl_region()));
        if let Shell::Layer(layer) = &self.shell {
            layer.set_layer(Layer::Bottom);
            layer.set_keyboard_interactivity(KeyboardInteractivity::None);
        }
        self.shell.surface().commit();
        let result = (|| {
            self.connection.flush()?;
            actions::save(png, self.image.density)
        })();
        self.shell.surface().set_input_region(None);
        if let Shell::Layer(layer) = &self.shell {
            layer.set_layer(Layer::Top);
            layer.set_keyboard_interactivity(KeyboardInteractivity::OnDemand);
        }
        self.shell.surface().commit();
        let restored = self.connection.flush();
        result?;
        restored?;
        Ok(())
    }

    /// 【贴图】【错误反馈】记录 result 中的失败并发送桌面通知；成功不增加无用提示
    pub fn report(&mut self, result: AppResult) {
        if let Err(error) = result {
            self.feedback.error(&error.to_string());
            self.dirty = true;
            log::error!("【贴图】【菜单动作】动作失败: {error}");
            crate::backend::notify::send_blocking(crate::backend::notify::Notice::Failed(
                error.to_string(),
            ));
        }
    }

    /// 【贴图】【菜单执行】关闭菜单后执行 action；qh 用于重建置顶角色，不销毁原图
    pub fn action(&mut self, action: PinAction, qh: &QueueHandle<Self>) {
        if !self.menu_enabled(action) {
            return;
        }
        self.popup = None;
        let result: AppResult = (|| {
            self.connection.flush()?;
            match action {
                PinAction::RotateLeft | PinAction::RotateRight => {
                    let clockwise = action == PinAction::RotateRight;
                    self.image.rotate(clockwise)?;
                    self.image_source = None;
                    self.feedback.rotated(clockwise);
                    self.resize(true, qh);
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
                    self.resize(true, qh);
                    self.feedback.zoom(self.image.zoom);
                }
                PinAction::AlwaysOnTop => {
                    let enabled = !self.image.always_on_top;
                    crate::config::pinned_preferences::save(
                        crate::config::pinned_preferences::Preference::AlwaysOnTop,
                        enabled,
                    )?;
                    self.image.always_on_top = enabled;
                    self.feedback.topmost(enabled);
                    self.recreate(qh);
                    self.resize(false, qh);
                }
                PinAction::Copy => {
                    let png = crate::features::pinned_image::density::with_dpr(
                        self.image.png()?,
                        self.image.density,
                    );
                    crate::backend::initialize_clipboard().copy_image_to_clipboard(&png)?;
                    self.feedback.copied_image();
                    self.dirty = true;
                }
                PinAction::SaveAs => self.save_as()?,
                PinAction::Close => self.exit = true,
            }
            Ok(())
        })();
        self.report(result);
    }
}
