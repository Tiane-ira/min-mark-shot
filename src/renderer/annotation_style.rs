//! 【标注样式】【绘制范围】窗口限制只用于绘制和损坏范围，不覆盖原图宽度或持久几何

use crate::{
    features::annotation_style::window::WindowUnits,
    types::{Annotation, AnnotationShape},
};
use tiny_skia::Rect;

/// 【标注样式】【实际损坏】按annotation与window返回包含窗口最小尺寸的损坏范围，保证局部剔除保留实际正文
pub(super) fn damage(annotation: &Annotation, window: WindowUnits) -> Rect {
    let stored = annotation.damage_bbox(false);
    let minimum = 1.5;
    let mut extra =
        (window.canvas(minimum) - annotation.stroke_width).max(0.0) / 2.0 + window.canvas(2.0);
    // 1. 【标注样式】【阴影单位】窗口单位大于画布单位时，额外包含稳定窗口阴影的实际范围
    let shadow_pad = super::visual_pad(annotation.stroke_width) - annotation.stroke_width / 2.0;
    extra += (window.canvas(shadow_pad) - shadow_pad).max(0.0);
    if matches!(annotation.shape, AnnotationShape::Arrow { .. }) {
        extra = extra.max(window.canvas(20.0));
    }
    stored.outset(extra, extra).unwrap_or(stored)
}
