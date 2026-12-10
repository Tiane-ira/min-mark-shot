//! 【贴图菜单测试】【偏好持久化】真实菜单动作保存后重新创建窗口，失败不修改当前选项

use super::*;
use crate::config::pinned_preferences;

/// 【贴图菜单测试】【内容创建】按 preferences 创建无原生窗口的测试内容，返回具有置顶能力的贴图状态
fn pin(preferences: &crate::config::Pinned) -> Pin {
    let png = crate::utils::encode_rgba(&[71, 92, 113, 255], 1, 1);
    let mut pin = Pin::new(PinnedImage::decode(&png, 1.0).unwrap(), None, preferences).unwrap();
    pin.top_supported = true;
    pin
}

/// 【贴图菜单测试】【开关往返】无参数，菜单写入 TOML 与旧 JSON 后新窗口恢复置顶选项，保留其他配置，无返回值
#[test]
fn menu_toggles_persist_for_new_pin_windows_in_both_config_formats() {
    for extension in ["toml", "json"] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join(format!("config.{extension}"));
        std::fs::write(&path, if extension == "toml" {
            "# keep\n[pinned]\nalways_on_top=true\nborder_width=3.0\n[custom]\nvalue=7\n"
        } else {
            r#"{"pinnedWindow":{"alwaysOnTop":true,"border":{"width":3.0}},"custom":{"value":7}}"#
        }).unwrap();
        let initial = crate::config::preferences::load(&path).unwrap().pinned;
        let mut current = pin(&initial);
        current
            .action_with(PinAction::AlwaysOnTop, |preference, enabled| {
                pinned_preferences::save_at(&path, preference, enabled)
            })
            .unwrap();
        let restored = crate::config::preferences::load(&path).unwrap().pinned;
        assert!(!restored.always_on_top, "menu did not save always_on_top");
        assert_eq!(restored.border_width, 3.0);
        let next = pin(&restored);
        assert!(!next.image.always_on_top);
        assert_eq!(
            crate::config::settings_store::source(&path).unwrap()["custom"]["value"],
            7
        );
        let mut next = next;
        next.action_with(PinAction::AlwaysOnTop, |preference, enabled| {
            pinned_preferences::save_at(&path, preference, enabled)
        })
        .unwrap();
        let restored = crate::config::preferences::load(&path).unwrap().pinned;
        assert!(restored.always_on_top);
    }
}

/// 【贴图菜单测试】【保存失败】无参数，模拟写入失败，菜单返回错误且当前开关保持原值，无返回值
#[test]
fn failed_preference_write_does_not_change_the_current_menu_toggle() {
    let mut current = pin(&crate::config::Pinned::default());
    let top = current.image.always_on_top;
    let result = current.action_with(PinAction::AlwaysOnTop, |_, _| {
        Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "test save denied",
        ))
    });
    assert!(result.is_err(), "menu did not attempt persistence");
    assert_eq!(current.image.always_on_top, top);
}
