//! 【X11集成测试】【私有显示】在显式指定的独立显示器验证持续捕获与滚动面板，不连接用户桌面

#![cfg(target_os = "linux")]

use mini_shot::{
    backend::{self, CaptureMethod, ScreenOverlay, session::Session, x11},
    types::OverlayEvent,
};
use std::time::Duration;
use x11rb::{connection::Connection, protocol::xproto::*, wrapper::ConnectionExt as _};

/// 【X11集成测试】【会话校验】无参数，只连接测试显式标记的X11显示器，返回私有连接
fn private_display() -> x11::connection::Display {
    let display =
        std::env::var("MINI_SHOT_TEST_X11_DISPLAY").expect("private X11 test marker required");
    assert_eq!(std::env::var("DISPLAY").unwrap(), display);
    assert_eq!(std::env::var("XDG_SESSION_TYPE").unwrap(), "x11");
    assert!(std::env::var_os("WAYLAND_DISPLAY").is_none());
    x11::connection::Display::connect().unwrap()
}

/// 【X11集成测试】【超时与唤醒】无参数，验证覆盖层无限等待可由后台句柄唤醒，超时不会空转
#[test]
#[ignore = "requires MINI_SHOT_TEST_X11_DISPLAY on an isolated Xvfb"]
fn overlay_wakes_without_polling_and_preserves_timeout() {
    let display = private_display();
    let mut overlay = backend::initialize_overlay(Session::X11(display)).unwrap();
    let wake = overlay.task_wake().unwrap();
    let thread = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(50));
        wake.notify();
    });
    assert!(matches!(
        overlay.next_event(None).unwrap(),
        OverlayEvent::Tick
    ));
    thread.join().unwrap();
    let started = std::time::Instant::now();
    assert!(matches!(
        overlay.next_event(Some(Duration::from_millis(30))).unwrap(),
        OverlayEvent::Tick
    ));
    assert!(started.elapsed() >= Duration::from_millis(25));
}

/// 【X11集成测试】【完整覆盖】无参数，屏幕覆盖层逐输出使用完整尺寸并绕过窗口管理器工作区约束
#[test]
#[ignore = "requires MINI_SHOT_TEST_X11_DISPLAY on an isolated Xvfb"]
fn overlays_use_output_geometry_and_override_redirect() {
    let display = private_display();
    let root = display.screen().root;
    let before = display
        .connection
        .query_tree(root)
        .unwrap()
        .reply()
        .unwrap()
        .children;
    let mut overlay = x11::overlay::Overlay::new(display.clone()).unwrap();
    let outputs = overlay.discovered_outputs().to_vec();
    overlay
        .present(&(0..outputs.len()).collect::<Vec<_>>())
        .unwrap();
    overlay.flush().unwrap();
    let after = display
        .connection
        .query_tree(root)
        .unwrap()
        .reply()
        .unwrap()
        .children;
    let windows: Vec<_> = after
        .into_iter()
        .filter(|window| !before.contains(window))
        .collect();
    assert_eq!(windows.len(), outputs.len());
    for (window, output) in windows.into_iter().zip(outputs) {
        let attributes = display
            .connection
            .get_window_attributes(window)
            .unwrap()
            .reply()
            .unwrap();
        assert!(attributes.override_redirect);
        let geometry = display
            .connection
            .get_geometry(window)
            .unwrap()
            .reply()
            .unwrap();
        assert_eq!(
            (i32::from(geometry.x), i32::from(geometry.y)),
            output.info.logical_position.unwrap()
        );
        assert_eq!(
            (i32::from(geometry.width), i32::from(geometry.height)),
            output.info.logical_size.unwrap()
        );
    }
}
