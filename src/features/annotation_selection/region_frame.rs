//! 【区域标注】【编辑外框】滤镜和放大镜的交互留白独立于遮罩和采样矩形

use super::{chrome, frame};
use crate::{
    features::annotation_style::window::WindowUnits,
    types::{Annotation, AnnotationShape},
};
use tiny_skia::Rect;

/// 【区域标注】【联合选框】按 annotation 与 window 返回未旋转操作框，非区域标注返回空值
pub(crate) fn bounds(annotation: &Annotation, window: WindowUnits) -> Option<Rect> {
    let body = match annotation.shape {
        AnnotationShape::Redact { filter } => filter.rect()?,
        _ => return None,
    };
    frame::outside(body, 0.0, window)
}

/// 【区域标注】【视觉映射】按 annotation 的真实轴心旋转 point，非区域标注保持原点
pub(crate) fn visual(annotation: &Annotation, point: chrome::Point) -> chrome::Point {
    match annotation.shape {
        AnnotationShape::Redact { filter } => filter.to_visual(point),
        _ => point,
    }
}

/// 【区域标注】【旋转连线】精简版不启用区域旋转把手
pub(crate) fn connector(
    _annotation: &Annotation,
    _window: WindowUnits,
) -> Option<(chrome::Point, chrome::Point)> {
    None
}

/// 【区域标注】【局部连线】按外框 rect 和窗口单位 window 返回未旋转的连线两端
pub(crate) fn stem(rect: Rect, window: WindowUnits) -> (chrome::Point, chrome::Point) {
    let top = (chrome::center(rect).0, rect.top());
    (top, (top.0, top.1 - window.canvas(26.0)))
}

/// 【区域标注】【控件重绘】按 annotation、window 返回包含正文、外框和把手的画布范围
pub(crate) fn damage(annotation: &Annotation, window: WindowUnits) -> Option<Rect> {
    let corners = chrome::corners(bounds(annotation, window)?);
    let padding = window.canvas(8.0);
    let body = annotation
        .bbox
        .outset(annotation.visual_pad(), annotation.visual_pad())?;
    let min_x = corners.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
    let min_y = corners.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
    let max_x = corners.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
    let max_y = corners.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
    Rect::from_ltrb(min_x - padding, min_y - padding, max_x + padding, max_y + padding)?
        .outset(padding, padding)?
        .join(&body)
}
