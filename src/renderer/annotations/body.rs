//! 【标注渲染】【正文实现】分派各类正文绘制，选框和旋转由外层组合

use super::*;

/// 【标注渲染】【正文分派】将 ann 绘入 p；text_editors、filters 提供缓存，active_text_id 控制文字编辑，无返回值
pub(super) fn draw(
    p: &mut Painter,
    ann: &Annotation,
    text_editors: &mut HashMap<u64, Editor<'static>>,
    filters: &HashMap<u64, crate::features::filter::raster::Raster>,
    active_text_id: Option<u64>,
) {
    let width = p.window_units().stroke(ann.stroke_width, 1.5, None);
    match &ann.shape {
        AnnotationShape::Arrow {
            line,
            style,
            line_style,
        } => {
            crate::features::arrow::draw::draw(
                p,
                line,
                *style,
                *line_style,
                ann.stroke_width,
                ann.color,
                ann.shadow_color,
            );
        }
        AnnotationShape::Rectangle {
            start,
            end,
            filled,
            radius,
            ..
        } => {
            if let Some(rect) = normalized_rect(*start, *end) {
                let radius = ann.style_units().canvas(*radius);
                if *filled {
                    fill_rect(p, &rect, ann.color, width, ann.shadow_color, radius);
                } else {
                    draw_rect(p, &rect, ann.color, width, ann.shadow_color, radius);
                }
            }
        }
        AnnotationShape::Pen { points } => {
            draw_pen(p, points, ann.color, ann.stroke_width, ann.shadow_color);
        }
        AnnotationShape::Redact { filter } => {
            if filter.mode.is_focus() {
                crate::features::filter::focus::draw_annotation(p, ann);
                return;
            }
            crate::features::filter::draw::draw(
                p,
                *filter,
                ann.color.alpha(),
                filters.get(&ann.id),
            );
        }
        AnnotationShape::Text { .. } => {
            let is_editing = active_text_id == Some(ann.id);
            let scale = p.scale();
            let pixel_phase = p.pixel_phase();
            if let Some(fonts) = p.fonts.as_mut() {
                let editor =
                    crate::tools::text::ensure_text_editor(ann, text_editors, fonts.system);
                let mut pixmap_mut = p.canvas.as_mut();
                render_text_annotation_with_caret(
                    ann,
                    editor,
                    fonts.system,
                    fonts.cache,
                    &mut pixmap_mut,
                    p.origin,
                    scale,
                    is_editing,
                    p.text_caret_visible,
                    Some(pixel_phase),
                );
            }
        }
    }
}
