use std::ffi::OsString;
use std::time::Instant;

use mark_shot::cli::arguments::{self, Command, Region};
use mark_shot::tools::Tool;
use mark_shot::types::Mode;

/// 【命令行测试】【参数构造】把测试字符串转换为系统参数并返回解析结果
fn parse(values: &[&str]) -> mark_shot::AppResult<arguments::Arguments> {
    arguments::parse(values.iter().map(OsString::from), Instant::now())
}

/// 【命令行测试】【默认入口】验证无参数时进入原生编辑器，显示器范围留给截图行为配置决定
#[test]
fn default_command_leaves_display_scope_to_capture_settings() {
    let Command::Editor(launch) = parse(&[]).unwrap().command else {
        panic!("expected editor")
    };
    assert_eq!(launch.mode, Mode::Editor);
    assert!(!launch.one_monitor);
}

/// 【命令行测试】【原版参数】验证显示器、逻辑区域、指针和文件名均保留到捕获任务
#[test]
fn parses_legacy_headless_flags() {
    let options = parse(&[
        "--capture-to",
        "/tmp/shots/",
        "--display",
        "DP-1",
        "--display",
        "DP-2",
        "--region",
        "-1920,0,1920,1080",
        "--include-cursor",
        "--output-name",
        "meeting",
    ])
    .unwrap();
    let Command::Capture(capture) = options.command else {
        panic!("expected capture")
    };
    assert_eq!(capture.displays, ["DP-1", "DP-2"]);
    assert_eq!(capture.region.unwrap().x, -1920);
    assert!(capture.include_cursor);
    assert_eq!(capture.output_name.as_deref(), Some("meeting"));
}

/// 【命令行测试】【非法输入】验证空区域、坐标溢出、非有限延迟和冲突命令均返回错误
#[test]
fn rejects_invalid_and_conflicting_options() {
    for region in ["0,0,0,2", "0,0,1", "0,0,-1,2", "2147483647,0,2,2"] {
        assert!(Region::parse(region).is_err());
    }
    for values in [
        vec!["--delay", "NaN"],
        vec!["--delay", "-1"],
        vec!["--capture-to", "shot.png", "--pin-clipboard"],
        vec!["--region", "0,0,1,1"],
        vec!["--full", "--ocr"],
        vec!["--recording-status", "--stop-recording"],
        vec!["--record", "--settings"],
    ] {
        assert!(parse(&values).is_err(), "{values:?}");
    }
}

/// 【命令行测试】【编辑参数】验证初始工具与颜色不丢失
#[test]
fn preserves_annotation_defaults() {
    let Command::Editor(launch) = parse(&[
        "--fullscreen",
        "--default-tool",
        "select",
        "--default-color",
        "#FF4D4D80",
    ])
    .unwrap()
    .command
    else {
        panic!("expected editor")
    };
    assert_eq!(launch.default_tool, Some(Tool::Pick));
    assert_eq!(launch.default_color.unwrap().alpha(), 128);
    assert!(launch.fullscreen);
}

/// 【命令行测试】【基础工具】验证基础绘图工具名称解析
#[test]
fn parses_retained_tool_aliases() {
    for (name, expected) in [
        ("rectangle", Tool::Rectangle),
        ("arrow", Tool::Arrow),
        ("pen", Tool::Pen),
        ("redact", Tool::Redact),
        ("text", Tool::Text),
    ] {
        let Command::Editor(launch) =
            parse(&["--default-tool", name, "--fullscreen-default-tool", name])
                .unwrap()
                .command
        else {
            panic!("expected editor")
        };
        assert_eq!(launch.default_tool, Some(expected));
        assert_eq!(launch.fullscreen_default_tool, Some(expected));
    }
}

/// 【命令行测试】【辅助进程】验证内部剪贴板参数不触发截图，也不被当作图片路径
#[test]
fn clipboard_helper_bypasses_capture_arguments() {
    let Command::Internal { kind, args } = parse(&[
        "--clipboard-daemon",
        "text",
        "primary",
        "--config",
        "/tmp/config.toml",
    ])
    .unwrap()
    .command
    else {
        panic!("expected helper")
    };
    assert_eq!(kind, "--clipboard-daemon");
    assert_eq!(args, ["text", "primary"]);
}

/// 【命令行测试】【离线帮助】验证帮助与版本可在没有 Wayland 会话时解析
#[test]
fn help_and_version_are_pure_commands() {
    assert!(matches!(parse(&["--help"]).unwrap().command, Command::Help));
    assert!(matches!(
        parse(&["--version"]).unwrap().command,
        Command::Version
    ));
    assert!(matches!(parse(&["-v"]).unwrap().command, Command::Version));
}
