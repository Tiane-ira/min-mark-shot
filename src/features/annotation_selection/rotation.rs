//! 【标注选框】【旋转投影】集中读取连接点，外移距离独立于持续画布倍率

use super::chrome::Point;
use crate::types::Annotation;

pub fn projected(start: Point, end: Point, unit: f32) -> Point {
    if unit == 1.0 {
        return end;
    }
    (
        start.0 + (end.0 - start.0) * unit,
        start.1 + (end.1 - start.1) * unit,
    )
}

pub(crate) fn connector(_annotation: &Annotation) -> Option<(Point, Point)> {
    None
}

pub(crate) fn window_connector_in_bounds(
    _annotation: &Annotation,
    _window: crate::features::annotation_style::window::WindowUnits,
    _allowed: Option<tiny_skia::Rect>,
) -> Option<(Point, Point)> {
    None
}
