//! 【标注命中】【正文规则】首次选择使用骨架或外接矩形，窗口容差独立于持久原图样式

use super::chrome::{self, Point};
use crate::{
    features::annotation_style::window::WindowUnits,
    types::{Annotation, AnnotationShape, SelectionHandle},
};
use tiny_skia::Rect;

/// 【标注命中】【位置检查】按point返回两个坐标是否均为有限值，不修改输入
fn finite(point: Point) -> bool {
    point.0.is_finite() && point.1.is_finite()
}

/// 【标注命中】【两点距离】按first与second返回欧氏距离，单位与输入坐标相同
fn distance(first: Point, second: Point) -> f32 {
    (first.0 - second.0).hypot(first.1 - second.1)
}

/// 【标注命中】【矩形正文】按bounds、point与tolerance返回扩容矩形是否包含指针，空范围拒绝命中
fn contains(bounds: Rect, point: Point, tolerance: f32) -> bool {
    point.0 >= bounds.left() - tolerance
        && point.0 <= bounds.right() + tolerance
        && point.1 >= bounds.top() - tolerance
        && point.1 <= bounds.bottom() + tolerance
}

/// 【标注命中】【原图选框】按annotation返回正文选框，范围按冻结原图裁切
pub fn unrotated_bounds(annotation: &Annotation) -> Option<Rect> {
    let bounds = match &annotation.shape {
        AnnotationShape::Arrow { line, .. } => {
            let points: Vec<_> = line.points().collect();
            let width = annotation.stroke_width;
            Rect::from_ltrb(
                points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min) - width,
                points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min) - width,
                points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max) + width,
                points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max) + width,
            )
        }
        _ => chrome::bounds(annotation),
    }?;
    annotation
        .frozen_bounds
        .map_or(Some(bounds), |canvas| bounds.intersect(&canvas))
}

/// 【标注命中】【本地指针】按annotation与point返回本地指针
pub fn local_point(annotation: &Annotation, point: Point) -> Point {
    match annotation.shape {
        AnnotationShape::Redact { filter } => filter.to_local(point),
        _ => point,
    }
}

/// 【标注命中】【首次正文】按annotation、point和window返回首次选择是否命中
pub fn initial(annotation: &Annotation, point: Point, window: WindowUnits) -> bool {
    if !finite(point) {
        return false;
    }
    let tolerance = window.canvas(8.0);
    if let Some(line) = annotation.shape.line() {
        return crate::features::line::geometry::insertion_at(
            line,
            local_point(annotation, point),
            tolerance + annotation.stroke_width * 0.5,
        )
        .is_some();
    }
    unrotated_bounds(annotation).is_some_and(|bounds| contains(bounds, point, tolerance))
}

/// 【标注命中】【已选边界】按bounds、point与window返回四角、四边或移动操作，边缘使用独立十窗口像素容差
pub fn bounds_drag(bounds: Rect, point: Point, window: WindowUnits) -> SelectionHandle {
    if !finite(point) {
        return SelectionHandle::None;
    }
    let tolerance = window.canvas(10.0);
    let left = (point.0 - bounds.left()).abs() <= tolerance;
    let right = (point.0 - bounds.right()).abs() <= tolerance;
    let top = (point.1 - bounds.top()).abs() <= tolerance;
    let bottom = (point.1 - bounds.bottom()).abs() <= tolerance;
    use SelectionHandle::*;
    match (left, right, top, bottom) {
        (true, _, true, _) => TopLeft,
        (_, true, true, _) => TopRight,
        (true, _, _, true) => BottomLeft,
        (_, true, _, true) => BottomRight,
        (true, _, _, _) => Left,
        (_, true, _, _) => Right,
        (_, _, true, _) => Top,
        (_, _, _, true) => Bottom,
        _ if contains(bounds, point, tolerance) => Move,
        _ => None,
    }
}

/// 【标注命中】【已选正文】按annotation、point与window返回最近线定点或通用边界操作
pub fn selected(annotation: &Annotation, point: Point, window: WindowUnits) -> SelectionHandle {
    if !finite(point) {
        return SelectionHandle::None;
    }
    if let AnnotationShape::Redact { filter } = annotation.shape {
        let local = filter.to_local(point);
        return super::frame::bounds(annotation, window)
            .filter(|frame| contains(*frame, local, window.canvas(10.0)))
            .map_or(SelectionHandle::None, |frame| {
                bounds_drag(frame, local, window)
            });
    }
    let local = local_point(annotation, point);
    if let Some(line) = annotation.shape.line() {
        let mut best = None;
        for (index, anchor) in line.points().enumerate() {
            let distance = distance(anchor, local);
            if distance <= window.canvas(if index < 2 { 12.0 } else { 11.2 })
                && best.is_none_or(|(_, previous)| distance < previous)
            {
                best = Some((index, distance));
            }
        }
        if let Some((index, _)) = best {
            return SelectionHandle::LinePoint(index);
        }
    }
    let bounds = if super::frame::padded(annotation) {
        super::frame::bounds(annotation, window)
    } else {
        unrotated_bounds(annotation)
    };
    bounds.map_or(SelectionHandle::None, |bounds| {
        bounds_drag(bounds, local, window)
    })
}
