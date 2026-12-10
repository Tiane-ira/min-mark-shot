//! 【工具栏回归】【编辑器同步】验证主副栏融合、无窗口分隔线整理与配置更新

mod geometry;

use super::{configure, update_toolbar};
use crate::{
    app::input::tests::editor,
    config::toolbar_layout::{Profile, ToolbarLayout},
    ui::{
        panel::UiPanel,
        toolbar::{ToolbarItem, catalog},
    },
};

/// 【工具栏回归】【配置列表】按 names 返回用于编辑器测试的按钮列表
fn items(names: &[&str]) -> Vec<ToolbarItem> {
    names
        .iter()
        .map(|name| catalog::parse(name).unwrap())
        .collect()
}

/// 【工具栏回归】【融合同步】无参数，选区与全屏模式均将主栏与侧栏融合到主工具栏，配置修改实时同步且无窗口模式清理多余分隔线
#[test]
fn unified_toolbar_merges_main_and_actions_across_modes() {
    let mut state = editor();
    let mut config = ToolbarLayout {
        main: items(&["pen", "copy"]),
        actions: items(&["scope", "separator", "copy", "undo"]),
        ..Default::default()
    };
    configure(&mut state, &config, true);
    assert_eq!(state.toolbar.profile, Profile::Fullscreen);
    assert_eq!(
        state.toolbar.items,
        items(&["pen", "copy", "separator", "scope", "separator", "undo"])
    );

    state.fullscreen_scope = true;
    configure(&mut state, &config, false);
    assert_eq!(state.toolbar.profile, Profile::Fullscreen);
    assert_eq!(
        state.toolbar.items,
        items(&["pen", "copy", "separator", "scope", "separator", "undo"])
    );

    config.actions = items(&["scope", "separator", "redo", "copy"]);
    configure(&mut state, &config, false);
    assert_eq!(
        state.toolbar.items,
        items(&["pen", "copy", "separator", "scope", "separator", "redo"])
    );

    state.fullscreen_scope = false;
    state.windowless = true;
    configure(&mut state, &config, false);
    assert_eq!(
        state.toolbar.items,
        items(&["pen", "copy", "separator", "redo"])
    );
}

/// 【工具栏回归】【单栏显隐】无参数，普通选区和全屏模式均只显示融合后的单一工具栏，动作副栏保持隐藏
#[test]
fn unified_toolbar_keeps_action_toolbar_hidden_in_selection_and_fullscreen() {
    let mut state = editor();
    let mut dirty = 0;
    state.selection.zone = tiny_skia::Rect::from_xywh(60.0, 60.0, 320.0, 240.0);
    update_toolbar(&mut state, &mut dirty);
    assert_eq!(
        (state.toolbar.opacity, state.action_toolbar.opacity),
        (1.0, 0.0)
    );
    assert!(state.action_toolbar.rect().is_none());
    let unified = state.toolbar.items.clone();
    let prefs = crate::config::preferences::current();
    assert!(
        prefs
            .toolbar_layout
            .main
            .iter()
            .chain(&prefs.toolbar_layout.actions)
            .filter(|item| !matches!(item, ToolbarItem::Seperator))
            .all(|item| unified.contains(item))
    );

    state.fullscreen_scope = true;
    update_toolbar(&mut state, &mut dirty);
    assert_eq!(
        (state.toolbar.opacity, state.action_toolbar.opacity),
        (1.0, 0.0)
    );
    assert!(state.action_toolbar.rect().is_none());
    assert_eq!(state.toolbar.items, unified);

    state.fullscreen_scope = false;
    update_toolbar(&mut state, &mut dirty);
    assert_eq!(
        (state.toolbar.opacity, state.action_toolbar.opacity),
        (1.0, 0.0)
    );
    assert!(state.action_toolbar.rect().is_none());
    assert_eq!(state.toolbar.items, unified);
}
