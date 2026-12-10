//! 【系统托盘测试】【Windows动态菜单】验证原生右键回调读取最新状态、交付延时与语言切换并释放菜单

#[path = "windows_menu_driver.rs"]
mod driver;

use crate::{
    features::desktop::{Action, Event, Reporter, tray::menu},
    ui::language::Language,
};
use driver::{Expected, Window};
use tokio::sync::{mpsc, watch};

/// 【系统托盘测试】【原生环境】无参数，返回测试窗口、菜单快照发送端和生产动作接收端
fn fixture() -> (
    Window,
    watch::Sender<menu::State>,
    mpsc::UnboundedReceiver<Event>,
) {
    let (sender, actions) = mpsc::unbounded_channel();
    let reporter = Reporter {
        sender,
        generation: 1,
        hotkey: false,
    };
    let (states, receiver) = watch::channel(menu::State {
        language: Language::Chinese,
        delayed: false,
    });
    let window = Window::new(reporter, receiver).expect("create native tray test window");
    (window, states, actions)
}

/// 【系统托盘测试】【动作接收】按 actions 返回唯一生产动作；无动作时返回空值，其他事件或重复交付直接失败
fn action(actions: &mut mpsc::UnboundedReceiver<Event>) -> Option<Action> {
    let result = match actions.try_recv() {
        Ok(Event::Action(action, None)) => Some(action),
        Err(mpsc::error::TryRecvError::Empty) => None,
        _ => panic!("unexpected native tray event"),
    };
    assert!(matches!(
        actions.try_recv(),
        Err(mpsc::error::TryRecvError::Empty)
    ));
    result
}

/// 【系统托盘测试】【实际延时选项】无参数，原生菜单交付全部预设秒数，取消入口随最新计划状态和语言更新；无返回值
#[test]
fn native_popup_delivers_all_delays_and_updates_cancel_state() {
    let (window, states, mut actions) = fixture();
    let chinese = vec![
        ("1 秒后", true),
        ("3 秒后", true),
        ("5 秒后", true),
        ("10 秒后", true),
        ("30 秒后", true),
        ("", false),
        ("取消延时截图", false),
    ];
    for (position, seconds) in [1, 3, 5, 10, 30].into_iter().enumerate() {
        window
            .open(Expected {
                submenu_position: 3,
                title: "延时截图",
                items: chinese.clone(),
                selected: Some(position),
            })
            .unwrap_or_else(|error| panic!("delay={seconds}: {error}"));
        assert_eq!(action(&mut actions), Some(Action::Delay(seconds)));
    }
    window
        .open(Expected {
            submenu_position: 3,
            title: "延时截图",
            items: chinese,
            selected: None,
        })
        .expect("cancel action stays disabled without a schedule");
    assert_eq!(action(&mut actions), None);
    states.send_modify(|state| {
        state.language = Language::English;
        state.delayed = true;
    });
    let mut english = vec![
        ("After 1 second", true),
        ("After 3 seconds", true),
        ("After 5 seconds", true),
        ("After 10 seconds", true),
        ("After 30 seconds", true),
        ("", false),
        ("Cancel Delayed Capture", true),
    ];
    window
        .open(Expected {
            submenu_position: 3,
            title: "Delayed Capture",
            items: english.clone(),
            selected: Some(6),
        })
        .expect("choose enabled cancel action after the separator");
    assert_eq!(action(&mut actions), Some(Action::CancelDelay));
    states.send_modify(|state| state.delayed = false);
    english[6].1 = false;
    window
        .open(Expected {
            submenu_position: 3,
            title: "Delayed Capture",
            items: english,
            selected: None,
        })
        .expect("cancel action becomes disabled after cancellation");
    assert_eq!(action(&mut actions), None);
}
