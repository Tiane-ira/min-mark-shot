//! 【截图工具栏】【定位同步】主副栏融合为单一工具栏，默认吸附选区右下方，外侧空间不足时浮于截图图层之上

use crate::{
    editor::{EditorState, dirty::mark_all_dirty},
    ui::{
        panel::{UiPanel, sync_panel_hover, sync_panel_rect},
        toolbar::{Toolbar, ToolbarButton, ToolbarItem},
    },
};
use tiny_skia::Rect;

#[cfg(test)]
mod tests;

/// 【截图工具栏】【状态刷新】按 state 的选区、手势和显示器更新统一工具栏；dirty 返回重绘显示器
pub fn update_toolbar(state: &mut EditorState, dirty: &mut u32) {
    let config = crate::config::preferences::current();
    configure(state, &config.toolbar_layout, false);
    let dock = super::toolbar_docking::prepare(state, config.capture.toolbar_position);
    let docked = dock != crate::config::capture::ToolbarPosition::Selection;
    let monitor = if state.toolbar.user_position.is_some() || docked {
        state.toolbar.monitor_idx
    } else {
        state.input.pointer.monitor_idx
    };
    let bounds = state.placements[monitor].size;
    let available = (bounds.0 as f32 - 16.0, bounds.1 as f32 - 16.0);
    let hidden = state.ui_hidden || state.selection.zone.is_none() || state.tool_active;
    let old_main = state.toolbar.rect();
    let old_main_monitor = state.toolbar.monitor_idx;
    let old_side = state.action_toolbar.rect();
    let old_side_monitor = state.action_toolbar.monitor_idx;
    let main_layout = state.toolbar.arrange(available);
    let main_position = if hidden {
        state.toolbar.position
    } else {
        let selection = state.selection.zone.and_then(|rect| {
            state
                .canvas_local_rect(rect, monitor)
                .and_then(|rect| rect.intersect(&state.placements[monitor].rect()?))
        });
        let dock_positions = docked.then(|| {
            super::toolbar_docking::positions(
                dock,
                (bounds.0 as f32, bounds.1 as f32),
                state.toolbar.size,
                None,
            )
        });
        dock_positions
            .map(|positions| positions.0)
            .or(state.toolbar.user_position)
            .unwrap_or_else(|| {
                let rect = selection.unwrap_or_else(|| {
                    Rect::from_xywh(0.0, 0.0, bounds.0 as f32, bounds.1 as f32).unwrap()
                });
                main_position(state, monitor, rect, state.toolbar.size, bounds)
            })
    };
    place(&mut state.toolbar, monitor, main_position, bounds, hidden);
    place(&mut state.action_toolbar, monitor, (0.0, 0.0), bounds, true);
    state.action_toolbar.hovered = None;
    let undo = !state.undo_stack.is_empty();
    let redo = !state.redo_stack.is_empty();
    let clear =
        !state.annotations.is_empty() || state.text_session.is_some() || state.pending.is_some();
    let busy = state.ann_drag.is_some() || state.input.mouse_down;
    disable(
        &mut state.toolbar,
        undo || state.pending.is_some(),
        redo,
        clear,
        busy,
    );
    let main_changed = main_layout || state.toolbar.dirty;
    let side_changed = state.action_toolbar.dirty;
    sync_panel_rect(
        &mut state.toolbar,
        old_main,
        old_main_monitor,
        main_changed,
        &mut state.damage_rects,
        dirty,
    );
    sync_panel_rect(
        &mut state.action_toolbar,
        old_side,
        old_side_monitor,
        side_changed,
        &mut state.damage_rects,
        dirty,
    );
    let hovered = if !hidden && state.toolbar.monitor_idx == state.input.pointer.monitor_idx {
        state.toolbar.hit_test(state.input.pointer.local).1
    } else {
        None
    };
    sync_panel_hover(&mut state.toolbar, hovered, &mut state.damage_rects, dirty);
    if main_layout {
        mark_all_dirty(dirty, state.placements.len());
    }
}

/// 【工具栏配置】【分隔线整理】去除首尾与连续分隔线，避免隐藏作用域按钮后留下相邻分隔线
fn normalize_items(items: impl IntoIterator<Item = ToolbarItem>) -> Vec<ToolbarItem> {
    let mut normalized = Vec::new();
    let mut separator = false;
    for item in items {
        if matches!(item, ToolbarItem::Seperator) {
            separator = !normalized.is_empty();
        } else {
            if separator {
                normalized.push(ToolbarItem::Seperator);
            }
            normalized.push(item);
            separator = false;
        }
    }
    normalized
}

/// 【工具栏配置】【会话同步】按 config 将主副栏融合应用到 state.toolbar，reset 清除旧位置并应用方向，不修改标注
pub(crate) fn configure(
    state: &mut EditorState,
    config: &crate::config::toolbar_layout::ToolbarLayout,
    reset: bool,
) {
    use crate::config::toolbar_layout::Profile;
    let profile = Profile::Fullscreen;
    let items = normalize_items(
        config
            .merged()
            .into_iter()
            .filter(|item| !state.windowless || !matches!(item, ToolbarItem::Button(ToolbarButton::Scope))),
    );
    let toolbar = &mut state.toolbar;
    if toolbar.items != items || toolbar.profile != profile || reset {
        toolbar.items = items.clone();
        toolbar.profile = profile;
        toolbar.orientation = if profile.vertical(config) {
            crate::ui::toolbar::Orientation::Vertical
        } else {
            crate::ui::toolbar::Orientation::Horizontal
        };
        toolbar.selected = items.iter().position(|item| matches!(item, ToolbarItem::Button(ToolbarButton::Tool(tool)) if *tool == state.selected_tool));
        toolbar.hovered = None;
        toolbar.disabled.clear();
        toolbar.user_position = None;
        if reset {
            toolbar.dock_override = None;
            toolbar.dock_monitor = None;
        }
        toolbar.drawn_look = None;
        toolbar.dirty = true;
    }
    state.action_toolbar.hovered = None;
    state.action_toolbar.user_position = None;
    if reset {
        state.action_toolbar.dock_override = None;
        state.action_toolbar.dock_monitor = None;
    }
}

/// 【截图工具栏】【可用状态】按 undo、redo、clear 和 busy 更新 toolbar 按钮，仅未实现集成入口保持禁用
fn disable(toolbar: &mut Toolbar, undo: bool, redo: bool, clear: bool, busy: bool) {
    let disabled = toolbar
        .items
        .iter()
        .enumerate()
        .filter_map(|(index, item)| {
            let disabled = match item {
                ToolbarItem::Button(ToolbarButton::Undo) => !undo || busy,
                ToolbarItem::Button(ToolbarButton::Redo) => !redo || busy,
                ToolbarItem::Button(ToolbarButton::Clear) => !clear || busy,
                _ => busy,
            };
            disabled.then_some(index)
        })
        .collect::<Vec<_>>();
    if toolbar.disabled != disabled {
        toolbar.disabled = disabled;
        toolbar.dirty = true;
    }
}

/// 【截图工具栏】【位置设置】按 bounds 限制 toolbar 的 position，更新 monitor 和 hidden，无返回值
fn place(
    toolbar: &mut Toolbar,
    monitor: usize,
    position: (f32, f32),
    bounds: (i32, i32),
    hidden: bool,
) {
    // 1. 【截图工具栏】【边界收敛】手动放置后尺寸仍可能变化，按本栏显示器重新限制整个矩形
    let inset = 8.0;
    let vertical_inset = inset;
    let position = (
        position
            .0
            .clamp(inset, (bounds.0 as f32 - toolbar.size.0 - inset).max(inset)),
        position.1.clamp(
            vertical_inset,
            (bounds.1 as f32 - toolbar.size.1 - vertical_inset).max(vertical_inset),
        ),
    );
    if toolbar.user_position.is_some() {
        toolbar.user_position = Some(position);
    }
    if toolbar.monitor_idx != monitor
        || toolbar.position != position
        || toolbar.interferes != hidden
    {
        toolbar.dirty = true;
    }
    toolbar.monitor_idx = monitor;
    toolbar.position = position;
    toolbar.render_pos = position;
    toolbar.interferes = hidden;
    // 1. 【截图工具栏】【显隐一致】原版选区完成才显示，隐藏时不留可命中的透明按钮
    toolbar.opacity = if hidden { 0.0 } else { 1.0 };
}

/// 【截图工具栏】【智能定位】优先在选区右下方外侧展示，外侧空间不足时浮于截图图层内右下方并避开标注
fn main_position(
    state: &EditorState,
    monitor: usize,
    selection: Rect,
    size: (f32, f32),
    bounds: (i32, i32),
) -> (f32, f32) {
    use super::avoidance::{self, CollectOptions, Weights};
    let screen = Rect::from_xywh(0.0, 0.0, bounds.0 as f32, bounds.1 as f32).unwrap();
    let scene = avoidance::collect(
        state,
        monitor,
        CollectOptions {
            exclude_toolbar: true,
            exclude_action_toolbar: true,
            exclude_settings: true,
            exclude_selection_size: true,
            exclude_popovers: true,
            exclude_translation: true,
            include_pointer: false,
            pointer_radius: 0.0,
        },
    );
    let clamp = |x: f32, y: f32| {
        Rect::from_xywh(
            x.clamp(8.0, (bounds.0 as f32 - size.0 - 8.0).max(8.0)),
            y.clamp(8.0, (bounds.1 as f32 - size.1 - 8.0).max(8.0)),
            size.0.max(1.0),
            size.1.max(1.0),
        )
    };
    let center_x = selection.left() + selection.width() / 2.0 - size.0 / 2.0;
    let center_y = selection.top() + selection.height() / 2.0 - size.1 / 2.0;
    let right_aligned_x = selection.right() - size.0;
    let bottom_aligned_y = selection.bottom() - size.1;
    let below_y = selection.bottom() + 8.0;
    let above_y = selection.top() - size.1 - 8.0;
    let right_x = selection.right() + 8.0;
    let left_x = selection.left() - size.0 - 8.0;

    // 1. 【截图工具栏】【外侧优先】默认从选区右下方外侧开始，按下方、上方、右侧、左侧外侧查找无重叠位置
    let mut outside = Vec::new();
    for (x, y) in [
        (right_aligned_x, below_y),
        (center_x, below_y),
        (selection.left(), below_y),
        (right_aligned_x, above_y),
        (center_x, above_y),
        (selection.left(), above_y),
        (right_x, bottom_aligned_y),
        (right_x, center_y),
        (right_x, selection.top()),
        (left_x, bottom_aligned_y),
        (left_x, center_y),
        (left_x, selection.top()),
    ] {
        if let Some(raw) = Rect::from_xywh(x, y, size.0.max(1.0), size.1.max(1.0)) {
            let clamped = avoidance::clamp_rect(raw, screen, 8.0);
            if clamped.intersect(&selection).is_none() {
                outside.push(clamped);
            }
        }
    }
    if !outside.is_empty() {
        let chosen = avoidance::best_candidate(outside, &scene, Weights::default());
        return chosen.map_or((8.0, 8.0), |rect| (rect.left(), rect.top()));
    }

    // 2. 【截图工具栏】【图层内浮层】选区外侧空间不足时浮于截图图层之上，优先选区内部右下角并避开标注
    let mut inside = Vec::new();
    let inner_bottom_y = selection.bottom() - size.1 - 8.0;
    let inner_top_y = selection.top() + 8.0;
    let inner_right_x = selection.right() - size.0 - 8.0;
    let inner_left_x = selection.left() + 8.0;
    for (x, y) in [
        (inner_right_x, inner_bottom_y),
        (inner_left_x, inner_bottom_y),
        (center_x, inner_bottom_y),
        (inner_right_x, inner_top_y),
        (center_x, inner_top_y),
        (inner_left_x, inner_top_y),
    ] {
        if let Some(rect) = clamp(x, y) {
            inside.push(rect);
        }
    }
    let chosen = avoidance::best_candidate(
        inside,
        &scene,
        Weights {
            selection: 0.0,
            ..Weights::default()
        },
    );
    chosen.map_or((8.0, 8.0), |rect| (rect.left(), rect.top()))
}
