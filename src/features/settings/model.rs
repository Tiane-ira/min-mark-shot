//! 【应用设置】【数据模型】定义设置分类、控件描述符、配置读写与输入校验

use crate::{
    config::{
        ClipboardImageScale, Config,
        capture::{ClickAction, FreezeScope, ToolbarPosition},
    },
    theme::Mode as ThemeMode,
    ui::language::Mode as LanguageMode,
};
use serde_json::Value;
use std::{io, path::Path};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    General,
    CaptureSave,
    PinNotify,
}

impl Tab {
    pub const ALL: [Self; 3] = [Self::General, Self::CaptureSave, Self::PinNotify];

    /// 【应用设置】【分类名称】按 chinese 返回设置页签显示名称
    pub fn label(self, chinese: bool) -> &'static str {
        match (self, chinese) {
            (Self::General, true) => "常规",
            (Self::General, false) => "General",
            (Self::CaptureSave, true) => "截图与保存",
            (Self::CaptureSave, false) => "Capture & Save",
            (Self::PinNotify, true) => "贴图与通知",
            (Self::PinNotify, false) => "Pin & Notify",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FieldId {
    SaveDirectory,
    FilenameFormat,
    MonthFormat,
}

impl FieldId {
    pub const ALL: &'static [Self] = &[Self::SaveDirectory, Self::FilenameFormat, Self::MonthFormat];

    /// 【应用设置】【字段路径】返回配置节与键名
    pub fn target(self) -> (&'static str, &'static str) {
        match self {
            Self::SaveDirectory => ("save", "directory"),
            Self::FilenameFormat => ("save", "filename_format"),
            Self::MonthFormat => ("save", "month_format"),
        }
    }

    /// 【应用设置】【字段取值】从 config 读取当前文本字段字符串
    pub fn value(self, config: &Config) -> String {
        match self {
            Self::SaveDirectory => config.save.directory.clone(),
            Self::FilenameFormat => config.save.filename_format.clone(),
            Self::MonthFormat => config.save.month_format.clone(),
        }
    }

    /// 【应用设置】【长度上限】返回单行文本字段的最大 UTF-8 字节数
    pub fn limit(self) -> usize {
        match self {
            Self::SaveDirectory => 260,
            Self::FilenameFormat | Self::MonthFormat => 96,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowId {
    Theme,
    Language,
    Autostart,
    TrayEnabled,
    ShortcutsEnabled,
    ScreenshotShortcut,
    #[cfg(target_os = "linux")]
    ActiveWindowShortcut,
    FreezeScope,
    HideOwnWindows,
    IncludeCursor,
    DoubleClickAction,
    ToolbarPosition,
    ToolbarIconSize,
    ToolbarFontSize,
    SaveDirectory,
    FilenameFormat,
    MonthFormat,
    RememberLastDir,
    PinnedAlwaysOnTop,
    ClipboardImageScale,
    PinnedBorderEnabled,
    PinnedBorderWidth,
    NotificationsEnabled,
    NotificationsPreview,
}

pub enum Control {
    Switch {
        section: &'static str,
        key: &'static str,
        checked: bool,
    },
    Segmented {
        section: &'static str,
        key: &'static str,
        labels: Vec<&'static str>,
        values: &'static [&'static str],
        selected: usize,
    },
    Select {
        section: &'static str,
        key: &'static str,
        labels: Vec<String>,
        values: &'static [&'static str],
        selected: usize,
    },
    Stepper {
        section: &'static str,
        key: &'static str,
        value: i32,
        min: i32,
        max: i32,
        unit: &'static str,
        float: bool,
    },
    Shortcut {
        section: &'static str,
        key: &'static str,
        value: String,
        allow_empty: bool,
    },
    Text(FieldId),
}

const GENERAL_ROWS: &[RowId] = &[
    RowId::Theme,
    RowId::Language,
    RowId::Autostart,
    RowId::TrayEnabled,
    RowId::ShortcutsEnabled,
    RowId::ScreenshotShortcut,
    #[cfg(target_os = "linux")]
    RowId::ActiveWindowShortcut,
];

const CAPTURE_SAVE_ROWS: &[RowId] = &[
    RowId::FreezeScope,
    RowId::HideOwnWindows,
    RowId::IncludeCursor,
    RowId::DoubleClickAction,
    RowId::ToolbarPosition,
    RowId::ToolbarIconSize,
    RowId::ToolbarFontSize,
    RowId::SaveDirectory,
    RowId::FilenameFormat,
    RowId::MonthFormat,
    RowId::RememberLastDir,
];

const PIN_NOTIFY_ROWS: &[RowId] = &[
    RowId::PinnedAlwaysOnTop,
    RowId::ClipboardImageScale,
    RowId::PinnedBorderEnabled,
    RowId::PinnedBorderWidth,
    RowId::NotificationsEnabled,
    RowId::NotificationsPreview,
];

/// 【应用设置】【页签项列表】按 tab 返回展示的设置行顺序
pub fn rows_for(tab: Tab) -> &'static [RowId] {
    match tab {
        Tab::General => GENERAL_ROWS,
        Tab::CaptureSave => CAPTURE_SAVE_ROWS,
        Tab::PinNotify => PIN_NOTIFY_ROWS,
    }
}

impl RowId {
    /// 【应用设置】【设置项标签】按 chinese 返回可读标签文本
    pub fn label(self, chinese: bool) -> &'static str {
        match (self, chinese) {
            (Self::Theme, true) => "界面主题",
            (Self::Theme, false) => "Theme",
            (Self::Language, true) => "界面语言",
            (Self::Language, false) => "Language",
            (Self::Autostart, true) => "开机启动",
            (Self::Autostart, false) => "Launch at login",
            (Self::TrayEnabled, true) => "显示托盘图标",
            (Self::TrayEnabled, false) => "System tray icon",
            (Self::ShortcutsEnabled, true) => "启用全局快捷键",
            (Self::ShortcutsEnabled, false) => "Global shortcuts",
            (Self::ScreenshotShortcut, true) => "截图快捷键",
            (Self::ScreenshotShortcut, false) => "Capture shortcut",
            #[cfg(target_os = "linux")]
            (Self::ActiveWindowShortcut, true) => "活动窗口快捷键",
            #[cfg(target_os = "linux")]
            (Self::ActiveWindowShortcut, false) => "Active window shortcut",
            (Self::FreezeScope, true) => "冻结屏幕范围",
            (Self::FreezeScope, false) => "Freeze scope",
            (Self::HideOwnWindows, true) => "截图时隐藏自身窗口",
            (Self::HideOwnWindows, false) => "Hide own windows",
            (Self::IncludeCursor, true) => "截图包含鼠标指针",
            (Self::IncludeCursor, false) => "Include cursor",
            (Self::DoubleClickAction, true) => "双击选区动作",
            (Self::DoubleClickAction, false) => "Double-click action",
            (Self::ToolbarPosition, true) => "工具栏位置",
            (Self::ToolbarPosition, false) => "Toolbar position",
            (Self::ToolbarIconSize, true) => "工具栏图标大小",
            (Self::ToolbarIconSize, false) => "Toolbar icon size",
            (Self::ToolbarFontSize, true) => "工具栏字号",
            (Self::ToolbarFontSize, false) => "Toolbar font size",
            (Self::SaveDirectory, true) => "保存目录",
            (Self::SaveDirectory, false) => "Save directory",
            (Self::FilenameFormat, true) => "文件名格式",
            (Self::FilenameFormat, false) => "Filename format",
            (Self::MonthFormat, true) => "月份子目录格式",
            (Self::MonthFormat, false) => "Month folder format",
            (Self::RememberLastDir, true) => "记住另存为目录",
            (Self::RememberLastDir, false) => "Remember Save As dir",
            (Self::PinnedAlwaysOnTop, true) => "贴图始终置顶",
            (Self::PinnedAlwaysOnTop, false) => "Pin always on top",
            (Self::ClipboardImageScale, true) => "剪贴板贴图缩放",
            (Self::ClipboardImageScale, false) => "Clipboard pin scale",
            (Self::PinnedBorderEnabled, true) => "显示贴图边框",
            (Self::PinnedBorderEnabled, false) => "Show pin border",
            (Self::PinnedBorderWidth, true) => "贴图边框宽度",
            (Self::PinnedBorderWidth, false) => "Pin border width",
            (Self::NotificationsEnabled, true) => "桌面通知",
            (Self::NotificationsEnabled, false) => "Desktop notifications",
            (Self::NotificationsPreview, true) => "通知显示截图预览",
            (Self::NotificationsPreview, false) => "Notification preview",
        }
    }

    /// 【应用设置】【控件构造】按 config 与 chinese 生成当前行的交互控件状态
    pub fn control(self, config: &Config, chinese: bool) -> Control {
        match self {
            Self::Theme => Control::Segmented {
                section: "ui",
                key: "theme",
                labels: if chinese {
                    vec!["浅色", "深色", "系统"]
                } else {
                    vec!["Light", "Dark", "System"]
                },
                values: &["light", "dark", "system"],
                selected: match config.ui.theme {
                    ThemeMode::Light => 0,
                    ThemeMode::Dark => 1,
                    ThemeMode::System => 2,
                },
            },
            Self::Language => Control::Segmented {
                section: "ui",
                key: "language",
                labels: if chinese {
                    vec!["系统", "中文", "English"]
                } else {
                    vec!["System", "中文", "English"]
                },
                values: &["", "chinese", "english"],
                selected: match config.ui.mode(config.language.as_deref()) {
                    LanguageMode::System => 0,
                    LanguageMode::Chinese => 1,
                    LanguageMode::English => 2,
                },
            },
            Self::Autostart => Control::Switch {
                section: "desktop",
                key: "autostart",
                checked: config.desktop.autostart,
            },
            Self::TrayEnabled => Control::Switch {
                section: "desktop",
                key: "tray_enabled",
                checked: config.desktop.tray_enabled,
            },
            Self::ShortcutsEnabled => Control::Switch {
                section: "desktop",
                key: "shortcuts_enabled",
                checked: config.desktop.shortcuts_enabled,
            },
            Self::ScreenshotShortcut => Control::Shortcut {
                section: "desktop",
                key: "screenshot_shortcut",
                value: config.desktop.screenshot_shortcut.clone(),
                allow_empty: false,
            },
            #[cfg(target_os = "linux")]
            Self::ActiveWindowShortcut => Control::Shortcut {
                section: "desktop",
                key: "active_window_shortcut",
                value: config.desktop.active_window_shortcut.clone(),
                allow_empty: true,
            },
            Self::FreezeScope => Control::Segmented {
                section: "capture",
                key: "freeze_scope",
                labels: if chinese {
                    vec!["全部屏幕", "光标所在屏"]
                } else {
                    vec!["All screens", "Cursor screen"]
                },
                values: &["all-screens", "cursor-screen"],
                selected: match config.capture.freeze_scope {
                    FreezeScope::AllScreens => 0,
                    FreezeScope::CursorScreen => 1,
                },
            },
            Self::HideOwnWindows => Control::Switch {
                section: "capture",
                key: "hide_own_windows",
                checked: config.capture.hide_own_windows,
            },
            Self::IncludeCursor => Control::Switch {
                section: "startup",
                key: "include_cursor",
                checked: config.startup.include_cursor,
            },
            Self::DoubleClickAction => Control::Select {
                section: "capture",
                key: "double_click_action",
                labels: if chinese {
                    ["无", "复制", "保存", "另存为", "贴图", "取消"]
                } else {
                    ["None", "Copy", "Save", "Save as", "Pin", "Cancel"]
                }
                .into_iter()
                .map(str::to_owned)
                .collect(),
                values: &["none", "copy", "save", "save-as", "pin", "cancel"],
                selected: match config.capture.double_click_action {
                    ClickAction::None => 0,
                    ClickAction::Copy => 1,
                    ClickAction::Save => 2,
                    ClickAction::SaveAs => 3,
                    ClickAction::Pin => 4,
                    ClickAction::Cancel => 5,
                },
            },
            Self::ToolbarPosition => Control::Select {
                section: "capture",
                key: "toolbar_position",
                labels: if chinese {
                    ["跟随选区", "顶部", "底部", "左侧", "右侧"]
                } else {
                    ["Selection", "Top", "Bottom", "Left", "Right"]
                }
                .into_iter()
                .map(str::to_owned)
                .collect(),
                values: &["selection", "top", "bottom", "left", "right"],
                selected: match config.capture.toolbar_position {
                    ToolbarPosition::Selection => 0,
                    ToolbarPosition::Top => 1,
                    ToolbarPosition::Bottom => 2,
                    ToolbarPosition::Left => 3,
                    ToolbarPosition::Right => 4,
                },
            },
            Self::ToolbarIconSize => Control::Stepper {
                section: "toolbar",
                key: "icon_size",
                value: config.toolbar.icon_size.clamp(12, 48) as i32,
                min: 12,
                max: 48,
                unit: "px",
                float: false,
            },
            Self::ToolbarFontSize => Control::Stepper {
                section: "toolbar",
                key: "font_size",
                value: config.toolbar.font_size.clamp(8, 24) as i32,
                min: 8,
                max: 24,
                unit: "px",
                float: false,
            },
            Self::SaveDirectory => Control::Text(FieldId::SaveDirectory),
            Self::FilenameFormat => Control::Text(FieldId::FilenameFormat),
            Self::MonthFormat => Control::Text(FieldId::MonthFormat),
            Self::RememberLastDir => Control::Switch {
                section: "save",
                key: "remember_last_dir",
                checked: config.save.remember_last_dir,
            },
            Self::PinnedAlwaysOnTop => Control::Switch {
                section: "pinned",
                key: "always_on_top",
                checked: config.pinned.always_on_top,
            },
            Self::ClipboardImageScale => Control::Segmented {
                section: "pinned",
                key: "clipboard_image_scale",
                labels: if chinese {
                    vec!["自动", "系统缩放", "1.0"]
                } else {
                    vec!["Auto", "System", "1.0"]
                },
                values: &["auto", "system", "1.0"],
                selected: match config.pinned.clipboard_image_scale {
                    ClipboardImageScale::Auto => 0,
                    ClipboardImageScale::System => 1,
                    ClipboardImageScale::One => 2,
                },
            },
            Self::PinnedBorderEnabled => Control::Switch {
                section: "pinned",
                key: "border_enabled",
                checked: config.pinned.border_enabled,
            },
            Self::PinnedBorderWidth => Control::Stepper {
                section: "pinned",
                key: "border_width",
                value: config.pinned.border_width.round().clamp(0.0, 16.0) as i32,
                min: 0,
                max: 16,
                unit: "px",
                float: true,
            },
            Self::NotificationsEnabled => Control::Switch {
                section: "notifications",
                key: "enabled",
                checked: config.notifications.enabled,
            },
            Self::NotificationsPreview => Control::Switch {
                section: "notifications",
                key: "preview",
                checked: config.notifications.preview,
            },
        }
    }
}

/// 【应用设置】【按键格式化】将捕捉到的组合键格式化为可被 keys::parse 解析的标准配置文本
pub fn format_chord(chord: crate::keys::Chord) -> String {
    use crate::keys::Key;

    let mut parts: Vec<String> = Vec::new();
    if chord.mods.ctrl {
        parts.push("Ctrl".into());
    }
    if chord.mods.alt {
        parts.push("Alt".into());
    }
    if chord.mods.shift {
        parts.push("Shift".into());
    }
    if chord.mods.logo {
        parts.push("Super".into());
    }
    let key = match chord.key {
        Key::Escape => "Escape".into(),
        Key::Enter => "Return".into(),
        Key::Space => "Space".into(),
        Key::Tab => "Tab".into(),
        Key::Backspace => "Backspace".into(),
        Key::Delete => "Delete".into(),
        Key::Insert => "Insert".into(),
        Key::PrintScreen => "PrintScreen".into(),
        Key::Home => "Home".into(),
        Key::End => "End".into(),
        Key::PageUp => "PageUp".into(),
        Key::PageDown => "PageDown".into(),
        Key::Left => "Left".into(),
        Key::Right => "Right".into(),
        Key::Up => "Up".into(),
        Key::Down => "Down".into(),
        Key::F(n) => format!("F{n}"),
        Key::Char(c) if c.is_ascii_alphanumeric() => c.to_ascii_uppercase().to_string(),
        Key::Char(c) => c.to_string(),
    };
    parts.push(key);
    parts.join("+")
}

/// 【应用设置】【原子保存】按 path、section、key 校验并保存 value，返回最新强类型配置
pub fn save_setting(path: &Path, section: &str, key: &str, value: Value) -> io::Result<Config> {
    crate::config::preferences::write(path, section, key, value)?;
    crate::config::preferences::load(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// 【应用设置测试】【往返保存】验证常规、截图保存和贴图通知项写入并重新加载后保持一致，非法格式拒绝写入
    #[test]
    fn settings_round_trip_and_validation() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");

        let config = save_setting(&path, "ui", "theme", json!("dark")).unwrap();
        assert_eq!(config.ui.theme, ThemeMode::Dark);

        let config = save_setting(&path, "ui", "language", json!("chinese")).unwrap();
        assert_eq!(
            config.ui.mode(config.language.as_deref()),
            LanguageMode::Chinese
        );

        let config = save_setting(&path, "desktop", "tray_enabled", json!(false)).unwrap();
        assert!(!config.desktop.tray_enabled);

        let config = save_setting(&path, "toolbar", "icon_size", json!(28)).unwrap();
        assert_eq!(config.toolbar.icon_size, 28);
        assert!(save_setting(&path, "toolbar", "icon_size", json!(99)).is_err());

        let config = save_setting(&path, "pinned", "border_width", json!(4.0)).unwrap();
        assert_eq!(config.pinned.border_width, 4.0);

        let config = save_setting(&path, "notifications", "preview", json!(false)).unwrap();
        assert!(!config.notifications.preview);

        assert!(save_setting(&path, "save", "filename_format", json!("%Q")).is_err());
        assert!(
            save_setting(&path, "desktop", "screenshot_shortcut", json!("Bad+KeyName")).is_err()
        );
    }

    #[test]
    fn format_chord_round_trips_through_keys_parser() {
        use crate::keys::{Chord, Key, Mods, parse};

        let samples = [
            "Ctrl+Shift+A",
            "Alt+F4",
            "Super+PrintScreen",
            "PrintScreen",
            "Ctrl+Return",
            "Shift+Tab",
            "Ctrl+Alt+,",
        ];
        for sample in samples {
            let parsed = parse(sample).unwrap();
            let formatted = format_chord(parsed);
            assert_eq!(formatted, sample);
            assert_eq!(parse(&formatted).unwrap(), parsed);
        }

        let explicit = Chord {
            mods: Mods {
                ctrl: true,
                alt: true,
                shift: false,
                logo: false,
            },
            key: Key::Char('s'),
        };
        assert_eq!(format_chord(explicit), "Ctrl+Alt+S");
    }
}
