//! 【界面】【帧绘制】按显示器回调节奏合成并提交损坏区域

use super::*;

/// what has to be redrawed
#[derive(Clone, Copy)]
pub(super) enum Redraw {
    Area(Rect),
    Whole,
}

impl Redraw {
    pub(super) fn join(self, other: Redraw) -> Redraw {
        match (self, other) {
            (Redraw::Area(a), Redraw::Area(b)) => a.join(&b).map_or(Redraw::Whole, Redraw::Area),
            _ => Redraw::Whole,
        }
    }

    pub(super) fn area(self) -> Option<Rect> {
        match self {
            Redraw::Area(rect) => Some(rect),
            Redraw::Whole => None,
        }
    }
}

/// every monitor draws on its own frame callbacks
/// until then the damage piles up in `owed`
pub(super) struct Pacing {
    pub(super) owed: Vec<Option<Redraw>>,
    pub(super) dimmed_for: Vec<Option<Rect>>,
    pub(super) rendered: Vec<bool>,
    pub(super) foreground_residency: super::foreground_residency::Residency,
}

impl Pacing {
    pub(super) fn new(monitors: usize) -> Self {
        Self {
            owed: vec![None; monitors],
            dimmed_for: vec![None; monitors],
            rendered: vec![false; monitors],
            foreground_residency: Default::default(),
        }
    }

    pub(super) fn owes_to(&self, monitor_idx: usize) -> bool {
        self.owed[monitor_idx].is_some()
    }
}

/// What every monitor of one frame draws from.
pub(super) struct Frame {
    pub(super) active_text_id: Option<u64>,
    pub(super) current_color: tiny_skia::Color,
    pub(super) outline_color: tiny_skia::Color,
    pub(super) annotations_hidden: bool,
}

/// 【截图绘制】【损坏提交】用editor_state和overlay绘制dirty_mask指定的输出，annotations_hidden控制正文，pacing控制提交节奏，返回协议结果
pub(super) fn render_dirty_monitors(
    editor_state: &mut EditorState,
    overlay: &mut dyn ScreenOverlay,
    mut dirty_mask: u32,
    annotations_hidden: bool,
    pacing: &mut Pacing,
) -> Result<(), Box<dyn std::error::Error>> {
    crate::editor::text_session::sync_style(editor_state, &mut dirty_mask);
    crate::editor::text_composition::refresh_style(editor_state, &mut dirty_mask);
    let frame = Frame {
        active_text_id: active_text_id(editor_state),
        current_color: panels::settings::current_color(editor_state),
        outline_color: panels::settings::current_outline_color(editor_state),
        annotations_hidden,
    };
    editor_state.refresh_filters();
    super::selection_size::panels::prepare(editor_state);

    for i in 0..editor_state.captures.len() {
        if is_dirty(dirty_mask, i) {
            rebuild_layer(editor_state, i, &frame);
            // 1. 【截图绘制】【首次完整场景】首帧尚未恢复背景，面板局部通知不能缩小其范围
            let area = if !pacing.rendered[i] {
                Redraw::Whole
            } else {
                editor_state
                    .monitor_dirty_rect(i)
                    .map_or(Redraw::Whole, Redraw::Area)
            };
            pacing.owed[i] = Some(pacing.owed[i].map_or(area, |owed| owed.join(area)));
        }
        let Some(owed) = pacing.owed[i] else {
            continue;
        };
        // 2. 【截图绘制】【损坏保留】立即重建正文，合成与提交等待原生回调，清理损坏前保留尚未提交的范围
        if !overlay.ready(i) {
            continue;
        }
        pacing.owed[i] = None;
        let damage = render_monitor(
            editor_state,
            i,
            &frame,
            owed.area(),
            &mut pacing.dimmed_for[i],
        );
        pacing.rendered[i] = true;
        let native_scene = editor_state.region_rendering.native_scene;
        let opaque = editor_state.region_rendering.baked_background;
        let reclaim_transparent =
            native_scene && !opaque && pacing.foreground_residency.regional_due(i, Instant::now());
        super::frame_backdrop::stage(editor_state, overlay, i, damage, reclaim_transparent)?;
        pacing
            .foreground_residency
            .touched(i, native_scene, opaque, Instant::now());
    }
    overlay.flush()?;
    for capture in &editor_state.captures {
        capture.pixmap.release_pages();
    }

    Ok(())
}

/// 【文字绘制】【活动身份】从 state 返回当前候选或正文的显示身份，输入和撤销仍使用真实编辑器身份
pub(super) fn active_text_id(state: &EditorState) -> Option<u64> {
    state
        .text_session
        .as_ref()
        .map(|session| session.presented().id)
        .or_else(|| {
            state
                .text
                .editing
                .as_ref()
                .map(|editing| editing.annotation_id)
        })
}

pub(super) fn rebuild_layer(editor_state: &mut EditorState, i: usize, _frame: &Frame) {
    editor_state.prepare_region_layers();
    if editor_state.region_rendering.enabled && !editor_state.region_rendering.cached_annotations {
        return;
    }
    let layer_dirty = editor_state.monitor_layer_dirty_rect(i);
    if layer_dirty.is_none() && !editor_state.annotations_dirty {
        return;
    }
    let placement = &editor_state.placements[i];
    renderer::rebuild_annotations_layer(
        &mut renderer::Painter::new(&mut editor_state.annotations_layer[i])
            .with_scale(placement.scale)
            .with_frozen_image(renderer::FrozenImage::desktop(
                &editor_state.captures,
                &editor_state.placements,
            ))
            .with_text(
                &mut editor_state.text.font_system,
                &mut editor_state.text.swash_cache,
            )
            .with_origin(placement.offset()),
        &editor_state.annotations,
        &mut editor_state.text.editors,
        &editor_state.filters.images,
        editor_state
            .text_session
            .as_ref()
            .and_then(|session| session.original_id),
        layer_dirty,
    );
}

/// Draws one monitor's canvas and returns the region that changed
pub(super) fn render_monitor(
    editor_state: &mut EditorState,
    i: usize,
    frame: &Frame,
    mut dirty_rect: Option<Rect>,
    dimmed_for: &mut Option<Rect>,
) -> Option<DamageRect> {
    editor_state.prepare_region_layers();
    let is_mag_monitor = editor_state.magnifier_shown()
        && editor_state
            .magnifier
            .current
            .as_ref()
            .is_some_and(|m| m.monitor_idx == i);

    let zone = editor_state.selection.zone;
    let (local_sel, prev_local, edges) =
        selection_render_info(&zone, dimmed_for, &editor_state.placements[i]);
    let selection_dirty = *dimmed_for != zone;
    *dimmed_for = zone;

    let offset = editor_state.placements[i].offset();
    let scale = editor_state.placements[i].scale;
    if selection_dirty && let Some(ref mut rect) = dirty_rect {
        let border_width = crate::config::get().selection.border_width;
        let pad = (border_width * 2.0 + 10.0).max(12.0);
        for candidate in [local_sel.as_ref(), prev_local.as_ref()]
            .into_iter()
            .flatten()
        {
            if let Some(expanded) = crate::editor::dirty::expand_rect(candidate, pad)
                && let Some(joined) = rect.join(&expanded)
            {
                *rect = joined;
            }
        }
    }
    let text_caret_visible = super::text_caret::visible(editor_state);

    let damage = dirty_rect.as_ref().and_then(|r| {
        renderer::rect_bounds(
            &renderer::scale_rect(r, scale)?,
            editor_state.canvas[i].width(),
            editor_state.canvas[i].height(),
        )
    });

    let dragged_index = editor_state.dragged_index();
    let selection_handles = !editor_state.selection_locked();
    let hidden = frame.annotations_hidden;
    let selected_annotation = editor_state
        .selected_annotation_index()
        .filter(|_| !hidden && editor_state.text_session.is_none());
    let dirty = dirty_rect.as_ref();
    let toolbar = panel_to_draw(&mut editor_state.toolbar, i, dirty);
    let action_toolbar = panel_to_draw(&mut editor_state.action_toolbar, i, dirty);
    let settings_panel = panel_to_draw(&mut editor_state.settings_panel, i, dirty);
    let font_panel = panel_to_draw(&mut editor_state.font_panel, i, dirty);
    let color_picker = panel_to_draw(&mut editor_state.color_popover, i, dirty);
    let arrow_popover = panel_to_draw(&mut editor_state.arrow_popover, i, dirty);
    let line_popover = panel_to_draw(&mut editor_state.line_popover, i, dirty);
    let filter_popover = panel_to_draw(&mut editor_state.filter_popover, i, dirty);

    renderer::render_frame_with_state(
        &mut renderer::RenderRequest {
            canvas: &mut editor_state.canvas[i],
            capture: &editor_state.captures[i],
            frozen_image: renderer::FrozenImage::desktop(
                &editor_state.captures,
                &editor_state.placements,
            ),
            dimmed: &mut editor_state.dimmed[i],
            transparent_background: false,
            selection: local_sel.as_ref(),
            prev_selection: prev_local.as_ref(),
            dirty_rect: dirty_rect.as_ref(),
            selection_dirty,
            selection_edges: edges.as_ref().filter(|_| !editor_state.fullscreen_scope),
            selection_handles,
            selection_radius: 0.0,
            magnifier: editor_state.magnifier.current.as_ref(),
            is_mag_monitor,
            toolbar,
            action_toolbar,
            toolbar_tooltip: Some(&mut editor_state.toolbar_tooltip),
            settings_panel,
            font_panel,
            current_color: frame.current_color,
            outline_color: frame.outline_color,
            color_picker,
            arrow_popover,
            line_popover,
            filter_popover,
            text_context_menu: editor_state
                .text_context_menu
                .as_mut()
                .filter(|menu| menu.monitor_idx == i && !menu.native),
            icons_cache: &editor_state.icons_cache,
            annotations_layer: &editor_state.annotations_layer[i],
            offset,
            annotations_layer_empty: hidden
                || (editor_state.annotations.is_empty() && editor_state.pending_pen_baked == 0),
            pending: editor_state
                .text_session
                .as_ref()
                .map(|session| session.presented())
                .or(editor_state.pending.as_ref())
                .filter(|_| !hidden),
            pending_pen_baked: editor_state.pending_pen_baked,
            is_pending_selected: editor_state.ann_drag.is_some()
                || editor_state.text_session.as_ref().is_some_and(|session| {
                    session.original_id.is_some() && editor_state.selected_tool != Tool::Text
                }),
            dragged_index,
            selected_annotation,
            line_point: editor_state.line_session.selected_point.filter(|_| !hidden),
            annotations: &editor_state.annotations,
            filters: &editor_state.filters.images,
            text: renderer::TextContext {
                font_system: &mut editor_state.text.font_system,
                swash_cache: &mut editor_state.text.swash_cache,
                editors: &mut editor_state.text.editors,
            },
            active_text_id: frame.active_text_id,
            text_caret_visible,
            drawing_bounds: None,
            monitor_idx: i,
            toasts: &editor_state.toasts,
            size: (
                editor_state.placements[i].size.0 as f32,
                editor_state.placements[i].size.1 as f32,
            ),
            scale,
        },
        super::selection_size::panels::overlay(&editor_state.selection_size, i),
        editor_state
            .annotation_selection
            .cache
            .as_ref()
            .filter(|_| {
                editor_state
                    .annotation_selection
                    .frame
                    .is_some_and(|(monitor, _)| monitor == i && !hidden)
            }),
        false,
        editor_state
            .text_session
            .as_ref()
            .and_then(|session| session.original_id),
        editor_state
            .region_rendering
            .enabled
            .then_some(&editor_state.region_rendering),
    );
    super::selection_size::panels::draw_popup(editor_state, i, dirty_rect);

    damage
}

/// Everything the next frame starts from a clean slate.
pub(super) fn clear_frame_state(
    editor_state: &mut EditorState,
    dirty_mask: &mut u32,
    pacing: &Pacing,
) {
    editor_state.selection.prev_zone = editor_state.selection.zone;
    editor_state.prev_pending = editor_state.pending.clone();
    editor_state.magnifier.prev = editor_state.magnifier.current;
    editor_state.annotations_dirty = false;
    editor_state.damage_rects.clear();
    editor_state.layer_damage_rects.clear();
    let drawn = |monitor_idx: usize| !pacing.owes_to(monitor_idx);
    if drawn(editor_state.toolbar.monitor_idx) {
        editor_state.toolbar.dirty = false;
    }
    if drawn(editor_state.action_toolbar.monitor_idx) {
        editor_state.action_toolbar.dirty = false;
    }
    if drawn(editor_state.settings_panel.monitor_idx) {
        editor_state.settings_panel.dirty = false;
    }
    if drawn(editor_state.font_panel.monitor_idx) {
        editor_state.font_panel.dirty = false;
    }
    if drawn(editor_state.color_popover.monitor_idx) {
        editor_state.color_popover.dirty = false;
    }
    if drawn(editor_state.arrow_popover.monitor_idx) {
        editor_state.arrow_popover.dirty = false;
    }
    if drawn(editor_state.line_popover.monitor_idx) {
        editor_state.line_popover.dirty = false;
    }
    if drawn(editor_state.filter_popover.monitor_idx) {
        editor_state.filter_popover.dirty = false;
    }
    *dirty_mask = 0;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::region_rendering_test_support as support;
    use crate::tools::Tool;
    use crate::types::MouseButton;

    #[test]
    fn selection_drag_native_scene_keeps_bounded_damage_and_pixel_parity() {
        for scale in [1.0, 1.25] {
            let mut actual = support::editor(scale, true);
            let mut expected = support::editor(scale, true);
            for state in [&mut actual, &mut expected] {
                state.ui_hidden = true;
                state.selected_tool = Tool::Selection;
                state.selection.zone = None;
                state.selection.prev_zone = None;
                state.region_rendering.native_scene = true;
                state.region_rendering.baked_background = false;
                support::paint(state, None, false);
                support::finish_frame(state);
            }
            support::equal(&actual.canvas[0], &expected.canvas[0], "initial");

            let mut dirty_a = 0u32;
            let mut dirty_e = 0u32;
            support::pointer(&mut actual, (120.0, 90.0), Some((MouseButton::Left, true)), &mut dirty_a);
            support::pointer(&mut expected, (120.0, 90.0), Some((MouseButton::Left, true)), &mut dirty_e);
            support::paint(&mut actual, None, false);
            support::paint(&mut expected, None, false);
            support::finish_frame(&mut actual);
            support::finish_frame(&mut expected);

            let mut dimmed_actual = actual.selection.prev_zone;
            for pos in [(220.0, 180.0), (280.0, 230.0)] {
                dirty_a = 0;
                dirty_e = 0;
                support::pointer(&mut actual, pos, None, &mut dirty_a);
                support::pointer(&mut expected, pos, None, &mut dirty_e);

                let area = actual
                    .monitor_dirty_rect(0)
                    .expect("selection drag should yield bounded dirty rect");
                let frame = Frame {
                    active_text_id: None,
                    current_color: tiny_skia::Color::BLACK,
                    outline_color: tiny_skia::Color::TRANSPARENT,
                    annotations_hidden: false,
                };
                let damage = render_monitor(&mut actual, 0, &frame, Some(area), &mut dimmed_actual)
                    .expect("selection drag must produce Some(damage)");
                let full_w = actual.canvas[0].width();
                let full_h = actual.canvas[0].height();
                assert!(
                    damage.2 < full_w && damage.3 < full_h,
                    "expected bounded damage < {full_w}x{full_h}, got {damage:?}"
                );
                support::finish_frame(&mut actual);

                support::paint(&mut expected, None, false);
                support::finish_frame(&mut expected);

                support::equal(&actual.canvas[0], &expected.canvas[0], "selection drag");
            }
        }
    }
}
