//! 【工具栏回归】【多屏边界】覆盖全屏选区、异尺寸显示器和右下角吸附与图层内浮层回退

use super::super::update_toolbar;
use crate::{
    app::input::tests::editor,
    editor::EditorState,
    tools::Tool,
    types::{Annotation, AnnotationShape, Finish, Placement},
    ui::{
        panel::UiPanel,
        toolbar::{Toolbar, ToolbarButton, ToolbarItem},
    },
};

/// 【工具栏回归】【显示布局】按 screens 构造显示器位置和尺寸，返回不分配大屏像素的编辑器
fn screens(screens: &[(i32, i32, i32, i32)]) -> EditorState {
    let mut state = editor();
    state.placements = screens
        .iter()
        .map(|&(x, y, width, height)| Placement {
            position: (x, y),
            size: (width, height),
            scale: 1.0,
            native_size: None,
        })
        .collect();
    state
}

/// 【工具栏回归】【可见断言】按 toolbar 和 state 检查整个工具栏位于所属显示器的八像素边距内
fn assert_visible(toolbar: &Toolbar, state: &EditorState) {
    let bounds = state.placements[toolbar.monitor_idx].size;
    assert!(toolbar.position.0 >= 8.0 && toolbar.position.1 >= 8.0);
    assert!(toolbar.position.0 + toolbar.size.0 <= bounds.0 as f32 - 8.0);
    assert!(toolbar.position.1 + toolbar.size.1 <= bounds.1 as f32 - 8.0);
}

/// 【工具栏回归】【全屏选区】无参数，三屏全选与单屏全选时，融合工具栏始终限制在指针所在显示器，副栏保持隐藏
#[test]
fn full_selection_keeps_both_bars_inside_each_of_three_outputs() {
    let mut state = screens(&[
        (-1920, 0, 1920, 1080),
        (0, 0, 1920, 1080),
        (1920, 0, 1600, 2560),
    ]);
    for monitor in 0..3 {
        state.input.pointer.monitor_idx = monitor;
        let placement = &state.placements[monitor];
        let local = tiny_skia::Rect::from_xywh(
            placement.position.0 as f32,
            0.0,
            placement.size.0 as f32,
            placement.size.1 as f32,
        );
        for region in [
            local,
            tiny_skia::Rect::from_xywh(-1920.0, 0.0, 5440.0, 2560.0),
        ] {
            state.selection.zone = region;
            update_toolbar(&mut state, &mut 0);
            assert_eq!(state.toolbar.monitor_idx, monitor);
            assert_visible(&state.toolbar, &state);
            assert!(state.action_toolbar.rect().is_none());
        }
    }
}

/// 【工具栏回归】【异屏排版】无参数，融合工具栏移到小屏时按目标显示器换行并收敛位置，副栏保持隐藏
#[test]
fn moved_bars_reflow_and_clamp_against_their_own_outputs() {
    let mut state = screens(&[(0, 0, 1920, 1080), (1920, 0, 280, 320)]);
    state.selection.zone = tiny_skia::Rect::from_xywh(0.0, 0.0, 1920.0, 1080.0);
    update_toolbar(&mut state, &mut 0);
    state.toolbar.monitor_idx = 1;
    state.toolbar.user_position = Some((260.0, 300.0));
    update_toolbar(&mut state, &mut 0);
    assert_visible(&state.toolbar, &state);
    assert_eq!(state.toolbar.monitor_idx, 1);
    assert!(state.toolbar.size.0 <= 264.0);
    assert!(state.action_toolbar.rect().is_none());
}

/// 【工具栏回归】【右下吸附与图层浮层】无参数，默认展示在选区右下方外侧，外侧空间不足时浮于截图图层右下方并避开标注
#[test]
fn unified_toolbar_defaults_to_selection_bottom_right_and_overlays_when_crowded() {
    let mut state = screens(&[(0, 0, 1920, 1080)]);
    let selection = tiny_skia::Rect::from_xywh(300.0, 150.0, 700.0, 500.0).unwrap();
    state.selection.zone = Some(selection);
    update_toolbar(&mut state, &mut 0);
    assert_visible(&state.toolbar, &state);
    assert!(state.action_toolbar.rect().is_none());
    assert!(
        state
            .toolbar
            .items
            .contains(&ToolbarItem::Button(ToolbarButton::Tool(Tool::Pen)))
    );
    assert!(
        state
            .toolbar
            .items
            .contains(&ToolbarItem::Button(ToolbarButton::Finish(Finish::Copy)))
    );
    assert_eq!(
        state.toolbar.position.0 + state.toolbar.size.0,
        selection.right()
    );
    assert_eq!(state.toolbar.position.1, selection.bottom() + 8.0);

    // 1. 【工具栏回归】【外侧不足浮层】四周外侧均放不下时，工具栏浮于截图区域内部右下方
    let crowded = tiny_skia::Rect::from_xywh(100.0, 20.0, 1600.0, 1040.0).unwrap();
    state.selection.zone = Some(crowded);
    update_toolbar(&mut state, &mut 0);
    assert_visible(&state.toolbar, &state);
    assert_eq!(
        state.toolbar.position.0 + state.toolbar.size.0,
        crowded.right() - 8.0
    );
    assert_eq!(
        state.toolbar.position.1 + state.toolbar.size.1,
        crowded.bottom() - 8.0
    );

    // 2. 【工具栏回归】【满屏浮层】全屏选区落在屏幕右下角内边距处
    let fullscreen = tiny_skia::Rect::from_xywh(0.0, 0.0, 1920.0, 1080.0).unwrap();
    state.selection.zone = Some(fullscreen);
    update_toolbar(&mut state, &mut 0);
    assert_visible(&state.toolbar, &state);
    assert_eq!(
        state.toolbar.position.0 + state.toolbar.size.0,
        1920.0 - 8.0
    );
    assert_eq!(
        state.toolbar.position.1 + state.toolbar.size.1,
        1080.0 - 8.0
    );

    // 3. 【工具栏回归】【浮层避让标注】右下角已有标注时，图层内浮层自动避开标注
    let bottom_right_ann = tiny_skia::Rect::from_xywh(1300.0, 960.0, 620.0, 120.0).unwrap();
    state.annotations.push(Annotation {
        id: 1,
        shape: AnnotationShape::Rectangle {
            radius: 0.0,
            fixed_ratio: false,
            start: (bottom_right_ann.left(), bottom_right_ann.top()),
            end: (bottom_right_ann.right(), bottom_right_ann.bottom()),
            filled: false,
        },
        color: tiny_skia::Color::from_rgba8(239, 68, 68, 255),
        stroke_width: 3.0,
        style_scale: 1.0,
        bbox: bottom_right_ann,
        rotation_degrees: 0.0,
        shadow_color: tiny_skia::Color::TRANSPARENT,
        frozen_bounds: None,
    });
    update_toolbar(&mut state, &mut 0);
    assert_visible(&state.toolbar, &state);
    let toolbar_rect = state.toolbar.rect().unwrap();
    assert!(
        toolbar_rect.intersect(&bottom_right_ann).is_none(),
        "overlay toolbar must avoid bottom-right annotation: {toolbar_rect:?}"
    );
}
