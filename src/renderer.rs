mod capture_composite;
mod clipped;
pub(crate) use capture_composite::composite_precise;
pub use capture_composite::{capture_scale, composite};
pub(crate) mod pixel_bounds;

mod annotation_tile_blend;
mod annotation_tiles;
mod background_restore;
pub mod blurred_shadow;
mod dimming;
pub(crate) mod editor_text;
mod frame_scene;
pub mod frozen_image;
pub(crate) mod opaque_backdrop;
pub use dimming::init_dimming;
use dimming::{blit_rect, update_dimming_delta};

// Frame building and shared drawing stuff: paths, text, and annotations.
// UI component rendering lives in ui/<component>/draw.rs

pub mod annotation_stack;
mod annotation_style;
mod annotations;
mod filter_handles;
pub mod fixed_path;
mod glyph_run;
pub(crate) mod line_edit;
mod line_handles;
mod painter;
mod parallel_rows;
pub mod paths;
mod selection_border_damage;
mod selection_handles;
pub mod stroke_path;
pub mod text;
mod text_editing_frame;
mod text_preedit;

pub use annotations::{
    draw_annotation, selection_chrome_pad, shadow_color_for, stroke_pen_segment, visual_pad,
};
pub use frozen_image::FrozenImage;
pub use painter::{Icons, Painter};
pub use paths::{rect_bounds, rounded_rect_path, scale_rect};
pub use text::measure_line_width;

use crate::types::SelectionEdges;
use crate::types::annotations::Annotation;
use crate::ui::color_popover::ColorPickerPopover;
use crate::ui::magnifier::MagnifierState;
use crate::ui::panel::UiPanel;
use crate::ui::settings_panel::SettingsPanel;
use crate::ui::toolbar::Toolbar;
use cosmic_text::{Editor, FontSystem, SwashCache};
use std::collections::HashMap;
use tiny_skia::{Color, PathBuilder, Pixmap, Rect, Stroke, Transform};
use usvg::Tree;

pub struct TextContext<'a> {
    pub font_system: &'a mut FontSystem,
    pub swash_cache: &'a mut SwashCache,
    pub editors: &'a mut HashMap<u64, Editor<'static>>,
}

pub struct RenderRequest<'a> {
    // basic layers
    pub canvas: &'a mut Pixmap,
    pub capture: &'a crate::types::Capture,
    pub frozen_image: FrozenImage<'a>,
    pub dimmed: &'a mut Pixmap,
    pub transparent_background: bool,
    // selection + magnifier + toolbar
    pub selection: Option<&'a Rect>,
    pub prev_selection: Option<&'a Rect>,
    pub dirty_rect: Option<&'a Rect>,
    pub selection_edges: Option<&'a SelectionEdges>,
    /// 【截图选框】【控制点显示】锁定选区时隐藏八点把手，与透明背景语义分离
    pub selection_handles: bool,
    /// 【截图选框】【绘制半径】截图范围使用零，图片预览使用其独立配置，不影响标注组件选框
    pub selection_radius: f32,
    pub selection_dirty: bool,
    pub magnifier: Option<&'a MagnifierState>,
    pub is_mag_monitor: bool,
    pub toolbar: Option<&'a mut Toolbar>,
    pub action_toolbar: Option<&'a mut Toolbar>,
    pub toolbar_tooltip: Option<&'a mut crate::ui::tooltip::State>,
    pub settings_panel: Option<&'a mut SettingsPanel>,
    pub font_panel: Option<&'a mut crate::ui::font_panel::FontPanel>,
    pub current_color: Color,
    pub outline_color: Color,
    pub color_picker: Option<&'a mut ColorPickerPopover>,
    pub arrow_popover: Option<&'a mut crate::ui::choice_popover::ChoicePopover>,
    pub line_popover: Option<&'a mut crate::ui::choice_popover::ChoicePopover>,
    pub filter_popover: Option<&'a mut crate::ui::choice_popover::ChoicePopover>,
    pub text_context_menu: Option<&'a mut crate::ui::context_menu::ContextMenu>,
    pub icons_cache: &'a HashMap<&'static str, Tree>,
    pub offset: (f32, f32),
    // annotations
    pub annotations_layer: &'a Pixmap,
    pub annotations_layer_empty: bool,
    pub pending: Option<&'a Annotation>,
    pub pending_pen_baked: usize,
    pub is_pending_selected: bool,
    /// index of dragged annotation in `annotations`
    pub dragged_index: Option<usize>,
    pub selected_annotation: Option<usize>,
    pub line_point: Option<(u64, usize)>,
    pub annotations: &'a [Annotation],
    pub filters: &'a HashMap<u64, crate::features::filter::raster::Raster>,
    /// Everything needed to lay out and draw text.
    pub text: TextContext<'a>,
    pub active_text_id: Option<u64>,
    pub text_caret_visible: bool,
    pub drawing_bounds: Option<Rect>,
    pub monitor_idx: usize,
    pub toasts: &'a crate::ui::toast::Toasts,
    /// logical size of the monitor; canvas / scale is off by a fraction,
    /// and the loupe would flip at another spot than its damage does
    pub size: (f32, f32),
    pub scale: f32,
}

pub fn render_frame(req: &mut RenderRequest) {
    render_frame_with_selection_size(req, None, None);
}

/// 【截图绘制】【尺寸叠层】按 req 和 selection_size 合成屏幕，尺寸面板按原版位于工具栏上方或下方，无返回值
pub(crate) fn render_frame_with_selection_size(
    req: &mut RenderRequest,
    selection_size: Option<crate::ui::selection_size::cache::Overlay<'_>>,
    annotation_delete: Option<&crate::ui::annotation_selection::delete_cache::Cache>,
) {
    render_frame_with_state(req, selection_size, annotation_delete, false, None, None);
}

/// 【帧合成】按 req、尺寸叠层与局部背景状态合成当前屏幕帧，无返回值
pub(crate) fn render_frame_with_state(
    req: &mut RenderRequest,
    selection_size: Option<crate::ui::selection_size::cache::Overlay<'_>>,
    annotation_delete: Option<&crate::ui::annotation_selection::delete_cache::Cache>,
    background_changed: bool,
    original_text_id: Option<u64>,
    region: Option<&crate::editor::region_rendering::State>,
) {
    let s = req.scale;
    let dirty_rect = req.dirty_rect;
    if region.is_none() && background_changed {
        init_dimming(req.dimmed, req.selection, req.selection_edges, s);
        if let Some(selection) = req.selection {
            dimming::dim_hole_corners(
                req.dimmed,
                selection,
                req.selection_edges,
                s,
                req.selection_radius,
            );
        }
        req.selection_dirty = false;
    }
    frame_scene::draw(req, annotation_delete, original_text_id, region);

    let mut p = Painter::new(req.canvas)
        .with_scale(s)
        .with_icons(req.icons_cache)
        .with_text(req.text.font_system, req.text.swash_cache);

    if let Some(overlay) = selection_size
        .as_ref()
        .filter(|overlay| overlay.under_toolbars)
    {
        crate::ui::selection_size::cache::composite(&mut p, overlay, dirty_rect.copied());
    }

    if req.is_mag_monitor
        && let Some(mag) = req.magnifier
    {
        let point = (
            mag.pos.0 + f64::from(req.offset.0),
            mag.pos.1 + f64::from(req.offset.1),
        );
        if let Some((pixels, native)) = req
            .frozen_image
            .native_source((point.0 as f32, point.1 as f32))
        {
            crate::ui::magnifier::draw_at(
                &mut p,
                pixels,
                native,
                (mag.pos.0 as f32, mag.pos.1 as f32),
                req.size,
            );
        }
    }

    if let Some(tb) = req.toolbar.as_deref_mut()
        && tb.dirty
    {
        // 1. 【工具提示】【局部面板恢复】提示损坏可能只覆盖面板一部分，范围外不重复叠加半透明缓存
        p.clipped_panel(tb.rect(), dirty_rect.copied(), |p| {
            crate::ui::toolbar::draw_toolbar(p, tb)
        });
    }
    if let Some(tb) = req.action_toolbar.as_deref_mut()
        && tb.dirty
    {
        p.clipped_panel(tb.rect(), dirty_rect.copied(), |p| {
            crate::ui::toolbar::draw_toolbar(p, tb)
        });
    }

    if let Some(settings) = req.settings_panel.as_deref_mut()
        && settings.dirty
    {
        p.clipped_panel(settings.rect(), dirty_rect.copied(), |p| {
            crate::ui::settings_panel::draw_settings_panel(
                p,
                settings,
                req.current_color,
                req.outline_color,
            );
        });
    }
    if let Some(overlay) = selection_size
        .as_ref()
        .filter(|overlay| !overlay.under_toolbars)
    {
        crate::ui::selection_size::cache::composite(&mut p, overlay, dirty_rect.copied());
    }
    if let Some(color_picker) = req.color_picker.as_deref_mut()
        && color_picker.dirty
    {
        crate::ui::color_popover::draw_color_popover(&mut p, color_picker);
    }
    if let Some(panel) = req.font_panel.as_deref_mut()
        && panel.dirty
    {
        crate::ui::font_panel::draw::draw(&mut p, panel);
    }

    for (panel, kind) in [
        (
            req.arrow_popover.as_deref_mut(),
            crate::ui::line_properties::LineChoice::Heads,
        ),
        (
            req.line_popover.as_deref_mut(),
            crate::ui::line_properties::LineChoice::Pattern,
        ),
    ] {
        if let Some(panel) = panel
            && panel.dirty
        {
            crate::ui::line_properties::draw_popover(&mut p, panel, kind);
        }
    }

    if let Some(panel) = req.filter_popover.as_deref_mut()
        && panel.dirty
    {
        crate::ui::filter_properties::draw_popover(&mut p, panel);
    }

    if let Some(menu) = req.text_context_menu.as_deref_mut() {
        crate::ui::context_menu::draw::draw(&mut p, menu, dirty_rect);
    }
    if !req.toasts.items.is_empty() {
        crate::ui::toast::draw_toasts(&mut p, req.toasts, req.monitor_idx, dirty_rect);
    }
    if let Some(tooltip) = req.toolbar_tooltip.as_deref_mut() {
        crate::ui::tooltip::draw(&mut p, tooltip, req.monitor_idx, dirty_rect.copied());
    }
}
// ***************************/
/// SELECTION + DIMMING  ////
// **************************/
//
// The dim layer is `base` layer but darkened everywhere except inside the selection
//
// The bright rectangle's corners are rounded to the *inner* edge of the
// selection border, so the border doesn't have a hard-edged hole.
// rounded corners are only visual, the screenshot result won't have such corners
//
pub fn paste(canvas: &mut Pixmap, pixmap: &Pixmap, x: i32, y: i32) {
    let (cw, ch) = (canvas.width() as i32, canvas.height() as i32);
    let (x0, x1) = (x.max(0), (x + pixmap.width() as i32).min(cw));
    if x1 <= x0 {
        return;
    }
    let len = (x1 - x0) as usize * 4;
    let src_len = pixmap.width() as usize * 4;
    let skip = (x0 - x) as usize * 4;
    for row in y.max(0)..(y + pixmap.height() as i32).min(ch) {
        let src = &pixmap.data()[(row - y) as usize * src_len + skip..][..len];
        let at = (row * cw + x0) as usize * 4;
        canvas.data_mut()[at..at + len].copy_from_slice(src);
    }
}

/// Clears a rectangle to transparent in the persistent layer without anti-aliasing
/// by writing zeroes directly to the slice.
fn clear_rect_transparent(layer: &mut Pixmap, rect: &Rect) {
    let (w, h) = (layer.width(), layer.height());
    let Some((x, y, rw, rh)) = rect_bounds(rect, w, h) else {
        return;
    };
    let stride = (layer.width() * 4) as usize;
    let row_bytes = rw as usize * 4;
    let data = layer.data_mut();

    for row in 0..rh {
        let off = (y + row) as usize * stride + x as usize * 4;
        data[off..off + row_bytes].fill(0);
    }
}

/// Rebuilds the annotations layer.
///
/// If `dirty_rect` is provided (in local layer coordinates), clears and
/// redraws ONLY annotations whose visual bbox intersects with this area.
///
/// `None` indicates a full rebuild (first frame, resize, safety fallback).
/// 【文字事务】【持久图层】将 annotations 绘入 p，text_editors 和 filters 提供缓存，active_text_id 排除内联编辑的原始标注，dirty_rect 限制更新区域，无返回值
pub fn rebuild_annotations_layer(
    p: &mut Painter,
    annotations: &[Annotation],
    text_editors: &mut HashMap<u64, Editor<'static>>,
    filters: &HashMap<u64, crate::features::filter::raster::Raster>,
    active_text_id: Option<u64>,
    dirty_rect: Option<Rect>,
) {
    let offset = p.origin;
    let s = p.scale();
    let (lw, lh) = p.size();

    let Some(base_rect) = dirty_rect.or_else(|| Rect::from_xywh(0.0, 0.0, lw, lh)) else {
        return;
    };
    let Some(px_rect) = scale_rect(&base_rect, s) else {
        return;
    };

    let last_focus = annotations
        .iter()
        .enumerate()
        .rev()
        .find(|(_, ann)| {
            active_text_id != Some(ann.id) && crate::features::filter::focus::enabled(ann)
        })
        .map(|(idx, _)| idx);

    if dirty_rect.is_none() {
        crate::utils::transparent_pixmap::clear(p.canvas);
        for (idx, ann) in annotations.iter().enumerate() {
            if active_text_id == Some(ann.id) {
                continue;
            }
            if crate::features::filter::focus::enabled(ann) {
                if Some(idx) == last_focus {
                    crate::features::filter::focus::draw_group(
                        p,
                        annotations
                            .iter()
                            .filter(|item| active_text_id != Some(item.id)),
                    );
                }
                continue;
            }
            draw_annotation(p, ann, false, text_editors, filters, active_text_id);
        }
        return;
    }

    clear_rect_transparent(p.canvas, &px_rect);

    // Determine the integer bounds of the dirty rect within the layer.
    let lw = p.canvas.width();
    let lh = p.canvas.height();
    let x0 = (px_rect.left().floor() as i32).clamp(0, lw as i32) as u32;
    let y0 = (px_rect.top().floor() as i32).clamp(0, lh as i32) as u32;
    let x1 = (px_rect.right().ceil() as i32).clamp(0, lw as i32) as u32;
    let y1 = (px_rect.bottom().ceil() as i32).clamp(0, lh as i32) as u32;
    let tw = x1.saturating_sub(x0);
    let th = y1.saturating_sub(y0);

    // Allocate a clean temporary pixmap the size of the dirty rect.
    // Annotations are drawn into it with an offset that maps global
    // coordinates into temp-pixmap-local space, keeping shadow blending
    // identical to a full-rebuild (always transparent background).
    let Some(mut tmp) = Pixmap::new(tw, th) else {
        return;
    };
    let tmp_offset = (offset.0 + x0 as f32 / s, offset.1 + y0 as f32 / s);
    let mut tmp_painter = p.sub(&mut tmp).with_origin(tmp_offset);

    for (idx, ann) in annotations.iter().enumerate() {
        if active_text_id == Some(ann.id) {
            continue;
        }
        if crate::features::filter::focus::enabled(ann) {
            if Some(idx) == last_focus {
                crate::features::filter::focus::draw_group(
                    &mut tmp_painter,
                    annotations
                        .iter()
                        .filter(|item| active_text_id != Some(item.id)),
                );
            }
            continue;
        }
        let bounds = annotation_style::damage(ann, tmp_painter.window_units());
        let l = bounds.left() - offset.0;
        let t = bounds.top() - offset.1;
        let r = bounds.right() - offset.0;
        let b = bounds.bottom() - offset.1;

        if l < base_rect.right()
            && r > base_rect.left()
            && t < base_rect.bottom()
            && b > base_rect.top()
        {
            draw_annotation(
                &mut tmp_painter,
                ann,
                false,
                text_editors,
                filters,
                active_text_id,
            );
        }
    }

    // Composite the temp pixmap back into the real layer at the correct position.
    paste(p.canvas, &tmp, x0 as i32, y0 as i32);
}
