//! 【普通标注】【坐标接口】精简版保持无旋转恒等映射，保留既有调用签名

use super::Annotation;
use crate::features::annotation_style::window::WindowUnits;
use tiny_skia::Rect;

impl Annotation {
    pub fn uses_generic_rotation(&self) -> bool {
        false
    }

    pub fn rotation_center(&self) -> (f32, f32) {
        (self.bbox.x() + self.bbox.width() * 0.5, self.bbox.y() + self.bbox.height() * 0.5)
    }

    pub fn to_unrotated(&self, point: (f32, f32)) -> (f32, f32) {
        point
    }

    pub fn to_visual(&self, point: (f32, f32)) -> (f32, f32) {
        point
    }

    pub fn rotated_bounds(&self, bounds: Rect) -> Rect {
        bounds
    }

    pub fn generic_frame_corners(&self) -> Option<[(f32, f32); 4]> {
        None
    }

    pub(crate) fn generic_frame_corners_in_window(
        &self,
        _window: WindowUnits,
    ) -> Option<[(f32, f32); 4]> {
        None
    }

    pub fn generic_rotation_handle(&self) -> Option<((f32, f32), (f32, f32))> {
        None
    }

    pub(crate) fn generic_rotation_handle_in_window(
        &self,
        _window: WindowUnits,
    ) -> Option<((f32, f32), (f32, f32))> {
        None
    }
}
