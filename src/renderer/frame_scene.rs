//! 【截图绘制】【稳定场景】原有恒等视图的缓存正文、选择控件和动态叠层

use super::*;

/// 【截图绘制】【场景合成】按req、annotation_delete与collection绘制稳定视图的背景和画布正文，无返回值
pub(super) fn draw(
    req: &mut RenderRequest<'_>,
    annotation_delete: Option<&crate::ui::annotation_selection::delete_cache::Cache>,
    original_text_id: Option<u64>,
    region: Option<&crate::editor::region_rendering::State>,
) {
    let s = req.scale;
    if region.is_none() && req.selection_dirty {
        update_dimming_delta(
            req.dimmed,
            req.prev_selection,
            req.selection,
            req.selection_edges,
            s,
            req.selection_radius,
        );
    }
    let dirty_rect = req.dirty_rect;

    if let Some(region) = region {
        if region.native_scene && !region.baked_background {
            background_restore::clear_foreground(req);
        } else {
            background_restore::draw(req);
        }
        if region.cached_annotations {
            annotation_stack::draw_layers(req);
        } else {
            annotation_tiles::draw(req, original_text_id, region);
        }
    } else {
        if let Some(dirty) = dirty_rect {
            blit_rect(req.dimmed, req.canvas, dirty, s);
        } else {
            req.canvas.data_mut().copy_from_slice(req.dimmed.data());
        }

        annotation_stack::draw_layers(req);
    }

    if let Some(sel) = req.selection {
        selection_border_damage::draw(
            req.canvas,
            s,
            dirty_rect.copied(),
            sel,
            req.selection_edges,
            req.selection_radius,
        );
        if req.selection_handles {
            super::selection_handles::draw(
                req.canvas,
                s,
                dirty_rect.copied(),
                sel,
                req.selection_edges,
            );
        }
    }

    super::text_editing_frame::draw(req, req.offset, s, 1.0, dirty_rect.copied());

    if let Some(pending) = req.pending
        && req.is_pending_selected
    {
        Painter::new(req.canvas)
            .with_scale(s)
            .with_origin(req.offset)
            .with_drawing_bounds(req.drawing_bounds)
            .clipped(dirty_rect.copied(), |painter| {
                annotations::draw_annotation_handles_only(painter, pending);
                if let Some((id, index)) = req.line_point
                    && pending.id == id
                {
                    line_handles::highlight(painter, pending, index);
                }
            });
    }

    // Dynamic selection chrome: handles for the currently selected annotation
    if let Some(idx) = req.selected_annotation
        && let Some(ann) = req.annotations.get(idx)
    {
        Painter::new(req.canvas)
            .with_scale(s)
            .with_origin(req.offset)
            .with_drawing_bounds(req.drawing_bounds)
            .clipped(dirty_rect.copied(), |painter| {
                annotations::draw_annotation_handles_only(painter, ann);
                if let Some((id, index)) = req.line_point
                    && ann.id == id
                {
                    line_handles::highlight(painter, ann, index);
                }
            });
    }

    if let Some(cache) = annotation_delete {
        cache.composite(req.canvas, dirty_rect.copied());
    }
}
