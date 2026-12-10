//! 【截图配置测试】【兼容与优先级】验证 Qt 设置迁移、原文写入和命令行范围覆盖

use crate::config::{capture::*, preferences, settings_store};

/// 【截图配置测试】【原生配置】无参数，TOML 保存恢复完整策略，非法尺寸在设置入口拒绝
#[test]
fn native_capture_values_and_toolbar_validation_are_consistent() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("config.toml");
    settings_store::write(
        &path,
        &[
            ("capture.middle_click_action".into(), "copy".into()),
            ("capture.toolbar_position".into(), "left".into()),
            ("capture.show_hints".into(), false.into()),
            ("toolbar.font_size".into(), 24.into()),
        ],
    )
    .unwrap();
    let config = preferences::load(&path).unwrap();
    assert_eq!(config.capture.middle_click_action, ClickAction::Copy);
    assert_eq!(config.capture.toolbar_position, ToolbarPosition::Left);
    assert!(!config.capture.show_hints);
    assert!(Capture::default().show_hints);
    assert_eq!(config.toolbar.font_size, 24);
    assert!(preferences::write(&path, "toolbar", "icon_size", 49.into()).is_err());
    assert!(preferences::write(&path, "toolbar", "font_size", 7.into()).is_err());
}

/// 【截图配置测试】【范围覆盖】无参数，明确单屏和全部输出优先，普通配置不缩减全屏标注范围
#[test]
fn explicit_output_selection_overrides_default_freeze_scope() {
    let config = Capture {
        freeze_scope: FreezeScope::CursorScreen,
        ..Default::default()
    };
    assert!(config.one_monitor(false, false, false));
    assert!(!config.one_monitor(false, true, false));
    assert!(!config.one_monitor(false, false, true));
    assert!(config.one_monitor(true, false, true));
    assert!(!Capture::default().one_monitor(false, false, false));
}
