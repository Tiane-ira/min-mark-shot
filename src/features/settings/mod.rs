//! 【应用设置】【独立窗口】跨平台原生设置窗口，按单实例锁运行并实时保存配置

mod draw;
pub mod model;

use crate::{
    backend::window::{
        self, ScrollInput, WindowAction, WindowContent, WindowCursor, WindowEvent, WindowSpec,
        WindowWake,
    },
    config::Config,
    keys::Key,
    ui::{
        controls::{self, ChoiceEvent},
        fonts::UiFonts,
        language::Language,
        single_line::SingleLine,
    },
};
use draw::{HoverTarget, Layout, WINDOW_DEFAULT, WINDOW_MIN};
use model::{Control, FieldId, RowId, Tab, rows_for};
use std::{
    collections::HashMap,
    fs::OpenOptions,
    path::PathBuf,
};
use tiny_skia::{Pixmap, Rect};

struct ActiveChoice {
    row: RowId,
    section: &'static str,
    key: &'static str,
    values: &'static [&'static str],
    menu: controls::Choice,
}

struct SettingsWindow {
    config_path: PathBuf,
    config_display: String,
    config: Config,
    language: Language,
    tab: Tab,
    size: (u32, u32),
    scroll_y: f32,
    hovered: Option<HoverTarget>,
    active_field: Option<FieldId>,
    dragging_field: Option<FieldId>,
    recording_shortcut: Option<RowId>,
    choice: Option<ActiveChoice>,
    fields: HashMap<FieldId, SingleLine>,
    desktop_status: crate::features::desktop::status::Status,
    status_watcher: Option<notify::RecommendedWatcher>,
    fonts: UiFonts,
    cache: cosmic_text::SwashCache,
    icons: crate::renderer::Icons,
    viewport_cache: Option<Pixmap>,
    notice: Option<String>,
    error: Option<String>,
}

/// 【应用设置】【图标装载】加载设置窗口使用的矢量图标树
fn load_icons() -> crate::renderer::Icons {
    let opt = usvg::Options::default();
    let mut map = HashMap::new();
    for svg in [
        draw::SETTINGS_SVG,
        crate::ui::icons::CLOSE,
        crate::ui::icons::CHECK,
        crate::ui::icons::CHEVRON_DOWN,
    ] {
        if let Ok(tree) = usvg::Tree::from_str(svg, &opt) {
            map.insert(svg, tree);
        }
    }
    map
}

impl SettingsWindow {
    /// 【应用设置】【窗口构造】读取 config_path 最新配置并初始化编辑控件与字形缓存
    fn new(config_path: PathBuf) -> crate::AppResult<Self> {
        let config = crate::config::preferences::load(&config_path)?;
        let language = Language::resolve(
            std::env::var("MINI_SHOT_LANG").ok().as_deref(),
            config.ui.mode(config.language.as_deref()),
            sys_locale::get_locale().as_deref(),
        );
        let mut fonts = UiFonts::new();
        let mut fields = HashMap::new();
        for &field_id in FieldId::ALL {
            fields.insert(
                field_id,
                SingleLine::new(&field_id.value(&config), &mut fonts, field_id.limit()),
            );
        }
        let desktop_status = crate::features::desktop::status::read(&config_path);
        let config_display = config_path.display().to_string();
        let mut window = Self {
            config_path,
            config_display,
            config,
            language,
            tab: Tab::General,
            size: WINDOW_DEFAULT,
            scroll_y: 0.0,
            hovered: None,
            active_field: None,
            dragging_field: None,
            recording_shortcut: None,
            choice: None,
            fields,
            desktop_status,
            status_watcher: None,
            fonts,
            cache: cosmic_text::SwashCache::new(),
            icons: load_icons(),
            viewport_cache: None,
            notice: None,
            error: None,
        };
        window.preload_fonts();
        Ok(window)
    }

    pub fn chinese(&self) -> bool {
        self.language == Language::Chinese
    }

    /// 【应用设置】【按需字形】预先加载当前语言下可见标签、状态文案与配置文件路径所需字形
    fn preload_fonts(&mut self) {
        let chinese = self.chinese();
        let mut sample = String::new();
        sample.push_str(if chinese { "设置已保存" } else { "Settings Saved" });
        for &tab in &Tab::ALL {
            sample.push_str(tab.label(chinese));
            for &row in rows_for(tab) {
                sample.push_str(row.label(chinese));
                match row.control(&self.config, chinese) {
                    Control::Segmented { labels, .. } => {
                        for label in labels {
                            sample.push_str(label);
                        }
                    }
                    Control::Select { labels, .. } => {
                        for label in labels {
                            sample.push_str(&label);
                        }
                    }
                    _ => {}
                }
            }
        }
        sample.push_str(&self.desktop_status.tray.label(chinese));
        sample.push_str(&self.desktop_status.shortcuts.label(chinese));
        sample.push_str(if chinese {
            "托盘状态快捷键状态请按下快捷键...未设置"
        } else {
            "Tray ShortcutsPress keys...Not set"
        });
        sample.push_str(&self.config.desktop.screenshot_shortcut);
        sample.push_str(&self.config.desktop.active_window_shortcut);
        sample.push_str(&self.config_display);
        self.fonts.ensure_text(&sample);
    }

    /// 【应用设置】【字段位置】返回当前页签可见文本输入框在窗口坐标系中的内框
    fn field_inner_rect(&self, target: FieldId) -> Option<Rect> {
        let layout = Layout { size: self.size };
        let viewport = layout.viewport();
        let index = rows_for(self.tab)
            .iter()
            .position(|row| matches!(row.control(&self.config, self.chinese()), Control::Text(id) if id == target))?;
        let row_rect = layout.row(index, self.scroll_y);
        if row_rect.bottom() <= viewport.top() || row_rect.top() >= viewport.bottom() {
            return None;
        }
        Some(Layout::text_inner(Layout::control(row_rect)))
    }

    /// 【应用设置】【配置写入】原子保存单项配置、同步进程快照与界面状态；失败时在底栏显示错误
    fn save_value(&mut self, section: &str, key: &str, value: serde_json::Value) -> bool {
        match model::save_setting(&self.config_path, section, key, value) {
            Ok(config) => {
                let _ = crate::config::preferences::reload(&self.config_path);
                self.config = config;
                self.error = None;
                self.notice = Some(
                    if self.chinese() { "已保存" } else { "Saved" }.into(),
                );
                if section == "ui" && key == "theme" {
                    crate::theme::apply_saved(self.config.ui.theme);
                }
                if section == "ui" && key == "language" {
                    self.language = Language::resolve(
                        std::env::var("MINI_SHOT_LANG").ok().as_deref(),
                        self.config.ui.mode(self.config.language.as_deref()),
                        sys_locale::get_locale().as_deref(),
                    );
                    self.preload_fonts();
                }
                if section == "desktop"
                    && matches!(key, "tray_enabled" | "shortcuts_enabled")
                {
                    if self.config.desktop.enabled() {
                        let _ = crate::features::desktop::ensure();
                    }
                    self.desktop_status = crate::features::desktop::status::read(&self.config_path);
                    self.preload_fonts();
                }
                true
            }
            Err(error) => {
                let message = error.to_string();
                self.fonts.ensure_text(&message);
                self.error = Some(message);
                self.notice = None;
                false
            }
        }
    }

    /// 【应用设置】【提交输入】提交当前聚焦的文本字段；若校验失败则保留焦点并阻止关闭或切换
    fn commit_active_field(&mut self) -> bool {
        let Some(field_id) = self.active_field else {
            return true;
        };
        let text = self
            .fields
            .get(&field_id)
            .map(SingleLine::text)
            .unwrap_or_default();
        if text == field_id.value(&self.config) {
            self.active_field = None;
            self.dragging_field = None;
            return true;
        }
        let (section, key) = field_id.target();
        if self.save_value(section, key, serde_json::Value::String(text)) {
            self.active_field = None;
            self.dragging_field = None;
            true
        } else {
            false
        }
    }

    /// 【应用设置】【放弃输入】按 Esc 还原当前文本字段草稿并清除焦点
    fn cancel_active_field(&mut self) {
        let Some(field_id) = self.active_field.take() else {
            return;
        };
        self.dragging_field = None;
        let original = field_id.value(&self.config);
        if let Some(field) = self.fields.get_mut(&field_id) {
            field.set(&original, &mut self.fonts, false);
        }
        self.error = None;
    }

    /// 【应用设置】【悬停探测】按窗口坐标返回当前命中的可交互目标
    fn hit_test(&self, position: (f64, f64)) -> Option<HoverTarget> {
        let layout = Layout { size: self.size };
        if draw::contains(layout.close_button(), position) {
            return Some(HoverTarget::Close);
        }
        for (index, _) in Tab::ALL.iter().enumerate() {
            if draw::contains(layout.tab(index), position) {
                return Some(HoverTarget::Tab(index));
            }
        }
        let viewport = layout.viewport();
        if !draw::contains(viewport, position) {
            return None;
        }
        let chinese = self.chinese();
        for (index, &row_id) in rows_for(self.tab).iter().enumerate() {
            let row_rect = layout.row(index, self.scroll_y);
            if !draw::contains(row_rect, position) {
                continue;
            }
            let ctrl_rect = Layout::control(row_rect);
            if !draw::contains(ctrl_rect, position) {
                return None;
            }
            return Some(match row_id.control(&self.config, chinese) {
                Control::Segmented { labels, .. } => {
                    for i in 0..labels.len() {
                        if draw::contains(controls::segment(ctrl_rect, labels.len(), i), position) {
                            return Some(HoverTarget::Segment(row_id, i));
                        }
                    }
                    return None;
                }
                Control::Stepper { .. } => {
                    let (minus, plus) = Layout::stepper_buttons(ctrl_rect);
                    if draw::contains(minus, position) {
                        HoverTarget::StepperMinus(row_id)
                    } else if draw::contains(plus, position) {
                        HoverTarget::StepperPlus(row_id)
                    } else {
                        return None;
                    }
                }
                Control::Switch { .. }
                | Control::Select { .. }
                | Control::Shortcut { .. }
                | Control::Text(_) => HoverTarget::Control(row_id),
            });
        }
        None
    }

    /// 【应用设置】【点击分派】处理主区域交互点击，并提交失去焦点的文本字段
    fn handle_press(&mut self, position: (f64, f64)) -> WindowAction {
        let layout = Layout { size: self.size };
        if draw::contains(layout.close_button(), position) {
            self.recording_shortcut = None;
            return if self.commit_active_field() {
                WindowAction::Close
            } else {
                WindowAction::Redraw
            };
        }
        if position.1 < f64::from(draw::HEADER_H) {
            self.recording_shortcut = None;
            return WindowAction::Move;
        }
        for (index, &tab) in Tab::ALL.iter().enumerate() {
            if draw::contains(layout.tab(index), position) {
                self.recording_shortcut = None;
                if self.tab != tab && self.commit_active_field() {
                    self.tab = tab;
                    self.scroll_y = 0.0;
                    self.hovered = self.hit_test(position);
                }
                return WindowAction::Redraw;
            }
        }

        let target = self.hit_test(position);
        let clicked_shortcut = match target {
            Some(HoverTarget::Control(row_id))
                if matches!(row_id.control(&self.config, self.chinese()), Control::Shortcut { .. }) =>
            {
                Some(row_id)
            }
            _ => None,
        };
        if self.recording_shortcut.is_some() && clicked_shortcut.is_none() {
            self.recording_shortcut = None;
        }
        let clicked_field = match target {
            Some(HoverTarget::Control(row_id)) => match row_id.control(&self.config, self.chinese())
            {
                Control::Text(id) => Some(id),
                _ => None,
            },
            _ => None,
        };
        if self.active_field.is_some() && self.active_field != clicked_field && !self.commit_active_field() {
            return WindowAction::Redraw;
        }

        let Some(target) = target else {
            return WindowAction::Redraw;
        };
        let chinese = self.chinese();
        match target {
            HoverTarget::Segment(row_id, seg_idx) => {
                if let Control::Segmented {
                    section,
                    key,
                    values,
                    selected,
                    ..
                } = row_id.control(&self.config, chinese)
                    && seg_idx != selected
                    && let Some(&val) = values.get(seg_idx)
                {
                    self.save_value(section, key, serde_json::Value::String(val.into()));
                }
            }
            HoverTarget::StepperMinus(row_id) | HoverTarget::StepperPlus(row_id) => {
                let delta = if matches!(target, HoverTarget::StepperMinus(_)) {
                    -1
                } else {
                    1
                };
                if let Control::Stepper {
                    section,
                    key,
                    value,
                    min,
                    max,
                    float,
                    ..
                } = row_id.control(&self.config, chinese)
                {
                    let next = (value + delta).clamp(min, max);
                    if next != value {
                        let json_val = if float {
                            serde_json::json!(f64::from(next))
                        } else {
                            serde_json::json!(next)
                        };
                        self.save_value(section, key, json_val);
                    }
                }
            }
            HoverTarget::Control(row_id) => match row_id.control(&self.config, chinese) {
                Control::Switch {
                    section,
                    key,
                    checked,
                } => {
                    self.save_value(section, key, serde_json::Value::Bool(!checked));
                }
                Control::Select {
                    section,
                    key,
                    labels,
                    values,
                    selected,
                } => {
                    if let Some(idx) = rows_for(self.tab).iter().position(|&r| r == row_id) {
                        let ctrl = Layout::control(layout.row(idx, self.scroll_y));
                        self.choice = Some(ActiveChoice {
                            row: row_id,
                            section,
                            key,
                            values,
                            menu: controls::Choice::new(ctrl, labels, selected),
                        });
                    }
                }
                Control::Shortcut { .. } => {
                    self.recording_shortcut = if self.recording_shortcut == Some(row_id) {
                        None
                    } else {
                        Some(row_id)
                    };
                    self.error = None;
                    self.notice = None;
                }
                Control::Text(field_id) => {
                    let switching = self.active_field != Some(field_id);
                    self.active_field = Some(field_id);
                    self.dragging_field = Some(field_id);
                    if let Some(inner) = self.field_inner_rect(field_id)
                        && let Some(field) = self.fields.get_mut(&field_id)
                    {
                        if switching {
                            field.select_all(&mut self.fonts);
                        } else {
                            field.pointer(
                                &mut self.fonts,
                                (
                                    position.0 - f64::from(inner.left()),
                                    position.1 - f64::from(inner.top()),
                                ),
                                false,
                            );
                        }
                    }
                }
                _ => {}
            },
            HoverTarget::Close | HoverTarget::Tab(_) => {}
        }
        WindowAction::Redraw
    }

    /// 【应用设置】【按键录制】将捕捉到的键位保存为快捷键配置；Esc 取消，无修饰 Backspace/Delete 清空可选快捷键
    fn capture_shortcut(&mut self, input: &crate::backend::window::KeyInput) -> WindowAction {
        let Some(row_id) = self.recording_shortcut else {
            return WindowAction::None;
        };
        let Control::Shortcut {
            section,
            key,
            allow_empty,
            ..
        } = row_id.control(&self.config, self.chinese())
        else {
            self.recording_shortcut = None;
            return WindowAction::Redraw;
        };
        let no_mods = input.mods == crate::keys::Mods::default();
        if input.key == Some(Key::Escape) && no_mods {
            self.recording_shortcut = None;
            self.error = None;
            return WindowAction::Redraw;
        }
        if matches!(input.key, Some(Key::Backspace | Key::Delete)) && no_mods {
            if allow_empty {
                if self.save_value(section, key, serde_json::Value::String(String::new())) {
                    self.recording_shortcut = None;
                }
            } else {
                let message = if self.chinese() {
                    "截图快捷键不能为空"
                } else {
                    "Capture shortcut cannot be empty"
                }
                .to_string();
                self.fonts.ensure_text(&message);
                self.error = Some(message);
                self.notice = None;
            }
            return WindowAction::Redraw;
        }
        let Some(captured_key) = input.key else {
            return WindowAction::None;
        };
        let formatted = model::format_chord(crate::keys::Chord {
            mods: input.mods,
            key: captured_key,
        });
        self.fonts.ensure_text(&formatted);
        if self.save_value(section, key, serde_json::Value::String(formatted)) {
            self.recording_shortcut = None;
        }
        WindowAction::Redraw
    }
}

impl WindowContent for SettingsWindow {
    fn capturing_keys(&self) -> bool {
        self.recording_shortcut.is_some()
    }

    fn rounded_corners(&self) -> bool {
        true
    }

    fn connected(&mut self, wake: WindowWake) {
        self.status_watcher = crate::features::desktop::status::watch(&self.config_path, wake).ok();
    }

    fn close_requested(&mut self) -> bool {
        self.commit_active_field()
    }

    fn text_input_target(&self) -> Option<u64> {
        self.active_field
            .and_then(|id| self.fields.get(&id))
            .map(SingleLine::input_identity)
    }

    fn text_input_snapshot(
        &mut self,
        focus: crate::types::text_input::Focus,
        target_id: u64,
        previous: Option<&crate::types::text_input::Snapshot>,
        cause: crate::types::text_input::ChangeCause,
    ) -> Option<crate::types::text_input::Snapshot> {
        let field_id = self.active_field?;
        let inner = self.field_inner_rect(field_id)?;
        let field = self.fields.get_mut(&field_id)?;
        field.input_snapshot(&mut self.fonts, inner, focus, target_id, previous, cause)
    }

    fn cancel_text_input(&mut self) -> bool {
        self.active_field
            .and_then(|id| self.fields.get_mut(&id))
            .is_some_and(SingleLine::cancel_preedit)
    }

    fn scroll(&mut self, input: ScrollInput) -> WindowAction {
        if self.choice.take().is_some() {
            return WindowAction::Redraw;
        }
        let delta = if input.delta.1 != 0.0 {
            -input.delta.1 as f32
        } else {
            -input.angle.1 as f32 * 2.5
        };
        if delta == 0.0 {
            return WindowAction::None;
        }
        let max_scroll = Layout { size: self.size }.max_scroll(self.tab);
        let next = (self.scroll_y + delta).clamp(0.0, max_scroll);
        if (next - self.scroll_y).abs() > 0.01 {
            self.scroll_y = next;
            self.hovered = self.hit_test(input.position);
            WindowAction::Redraw
        } else {
            WindowAction::None
        }
    }

    fn cursor(&self, position: (f64, f64)) -> WindowCursor {
        if self.choice.is_some() {
            return WindowCursor::Default;
        }
        match self.hit_test(position) {
            Some(HoverTarget::Control(row_id)) => {
                if matches!(row_id.control(&self.config, self.chinese()), Control::Text(_)) {
                    WindowCursor::Text
                } else {
                    WindowCursor::Pointer
                }
            }
            Some(_) => WindowCursor::Pointer,
            None => WindowCursor::Default,
        }
    }

    fn draw(&mut self, canvas: &mut Pixmap, scale: f32) {
        draw::draw(self, canvas, scale);
    }

    fn event(&mut self, event: WindowEvent) -> WindowAction {
        match event {
            WindowEvent::Wake => {
                self.desktop_status = crate::features::desktop::status::read(&self.config_path);
                self.preload_fonts();
                return WindowAction::Redraw;
            }
            WindowEvent::Resize { size } => {
                self.size = size;
                self.scroll_y = self
                    .scroll_y
                    .clamp(0.0, Layout { size }.max_scroll(self.tab));
                self.choice = None;
                return WindowAction::Redraw;
            }
            _ => {}
        }

        if let Some(mut active) = self.choice.take() {
            let result = active.menu.event(&event, self.size);
            match result {
                ChoiceEvent::Selected(idx) => {
                    if let Some(&val) = active.values.get(idx) {
                        self.save_value(active.section, active.key, serde_json::Value::String(val.into()));
                    }
                    return WindowAction::Redraw;
                }
                ChoiceEvent::Closed => return WindowAction::Redraw,
                ChoiceEvent::Redraw => {
                    self.choice = Some(active);
                    return WindowAction::Redraw;
                }
                ChoiceEvent::Keep => {
                    self.choice = Some(active);
                    return WindowAction::None;
                }
            }
        }

        match event {
            WindowEvent::PointerMove { position } => {
                if let Some(field_id) = self.dragging_field
                    && let Some(inner) = self.field_inner_rect(field_id)
                    && let Some(field) = self.fields.get_mut(&field_id)
                {
                    field.pointer(
                        &mut self.fonts,
                        (
                            position.0 - f64::from(inner.left()),
                            position.1 - f64::from(inner.top()),
                        ),
                        true,
                    );
                    return WindowAction::Redraw;
                }
                let next_hover = self.hit_test(position);
                if next_hover != self.hovered {
                    self.hovered = next_hover;
                    return WindowAction::Redraw;
                }
                WindowAction::None
            }
            WindowEvent::PointerLeave => {
                self.dragging_field = None;
                if self.hovered.take().is_some() {
                    WindowAction::Redraw
                } else {
                    WindowAction::None
                }
            }
            WindowEvent::PointerButton {
                position,
                button: window::LEFT_BUTTON,
                pressed,
            } => {
                if pressed {
                    self.handle_press(position)
                } else {
                    self.dragging_field = None;
                    WindowAction::None
                }
            }
            WindowEvent::Key(input) => {
                if self.recording_shortcut.is_some() {
                    return self.capture_shortcut(&input);
                }
                if let Some(field_id) = self.active_field {
                    match input.key {
                        Some(Key::Enter) => {
                            self.commit_active_field();
                            WindowAction::Redraw
                        }
                        Some(Key::Escape) => {
                            self.cancel_active_field();
                            WindowAction::Redraw
                        }
                        _ => {
                            if let Some(field) = self.fields.get_mut(&field_id)
                                && field.key(&mut self.fonts, &input)
                            {
                                self.error = None;
                                WindowAction::Redraw
                            } else {
                                WindowAction::None
                            }
                        }
                    }
                } else if input.key == Some(Key::Escape) {
                    WindowAction::Close
                } else {
                    WindowAction::None
                }
            }
            WindowEvent::KeyRelease(input) => {
                if self.recording_shortcut.is_some() && input.key == Some(Key::PrintScreen) {
                    self.capture_shortcut(&input)
                } else {
                    WindowAction::None
                }
            }
            WindowEvent::TextInput(edit) => {
                if self.recording_shortcut.is_some() {
                    return WindowAction::None;
                }
                if let Some(field_id) = self.active_field
                    && let Some(field) = self.fields.get_mut(&field_id)
                {
                    let update = field.input_method(&mut self.fonts, edit);
                    if update.changed || update.text_changed {
                        self.error = None;
                        return WindowAction::Redraw;
                    }
                }
                WindowAction::None
            }
            WindowEvent::Focused(false) => {
                self.dragging_field = None;
                self.hovered = None;
                self.recording_shortcut = None;
                WindowAction::Redraw
            }
            _ => WindowAction::None,
        }
    }
}

/// 【应用设置】【单实例入口】按当前配置路径持有设置窗口锁并启动原生设置窗口，已有实例时静默返回
pub fn run() -> crate::AppResult {
    let config_path = std::path::absolute(crate::config::preferences::path()?)?;
    let lock_dir = crate::features::desktop::status::directory(&config_path)?;
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(lock_dir.join("settings.lock"))?;
    match lock.try_lock() {
        Ok(()) => {}
        Err(std::fs::TryLockError::WouldBlock) => return Ok(()),
        Err(error) => return Err(error.into()),
    }
    let window = SettingsWindow::new(config_path)?;
    let title = if window.chinese() {
        "Mini Shot — 设置"
    } else {
        "Mini Shot — Settings"
    }
    .into();
    let spec = WindowSpec {
        title,
        app_id: "mini-shot-settings".into(),
        size: WINDOW_DEFAULT,
        minimum: WINDOW_MIN,
    };
    let result = window::run(spec, window);
    drop(lock);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{backend::window::KeyInput, keys::Mods};

    fn test_window(dir: &tempfile::TempDir) -> SettingsWindow {
        let path = dir.path().join("config.toml");
        std::fs::write(&path, "[desktop]\nscreenshot_shortcut = \"PrintScreen\"\n").unwrap();
        SettingsWindow::new(path).unwrap()
    }

    fn shortcut_control_center(window: &SettingsWindow, target: RowId) -> (f64, f64) {
        let layout = Layout { size: window.size };
        let index = rows_for(window.tab)
            .iter()
            .position(|&row| row == target)
            .unwrap();
        let ctrl = Layout::control(layout.row(index, window.scroll_y));
        (
            f64::from(ctrl.left() + ctrl.width() * 0.5),
            f64::from(ctrl.top() + ctrl.height() * 0.5),
        )
    }

    #[test]
    fn shortcut_key_capture_records_cancels_and_handles_printscreen_release() {
        let dir = tempfile::tempdir().unwrap();
        let mut window = test_window(&dir);
        let pos = shortcut_control_center(&window, RowId::ScreenshotShortcut);

        assert!(!window.capturing_keys());
        window.event(WindowEvent::PointerButton {
            position: pos,
            button: window::LEFT_BUTTON,
            pressed: true,
        });
        assert!(window.capturing_keys());

        // Escape cancels without modifying the saved shortcut.
        window.event(WindowEvent::Key(KeyInput {
            key: Some(Key::Escape),
            text: String::new(),
            mods: Mods::default(),
        }));
        assert!(!window.capturing_keys());
        assert_eq!(window.config.desktop.screenshot_shortcut, "PrintScreen");

        // Record Ctrl+Alt+S via key press.
        window.event(WindowEvent::PointerButton {
            position: pos,
            button: window::LEFT_BUTTON,
            pressed: true,
        });
        assert!(window.capturing_keys());
        window.event(WindowEvent::Key(KeyInput {
            key: Some(Key::Char('s')),
            text: String::new(),
            mods: Mods {
                ctrl: true,
                alt: true,
                shift: false,
                logo: false,
            },
        }));
        assert!(!window.capturing_keys());
        assert_eq!(window.config.desktop.screenshot_shortcut, "Ctrl+Alt+S");

        // Windows PrintScreen arrives on KeyRelease only.
        window.event(WindowEvent::PointerButton {
            position: pos,
            button: window::LEFT_BUTTON,
            pressed: true,
        });
        assert!(window.capturing_keys());
        window.event(WindowEvent::KeyRelease(KeyInput {
            key: Some(Key::PrintScreen),
            text: String::new(),
            mods: Mods::default(),
        }));
        assert!(!window.capturing_keys());
        assert_eq!(window.config.desktop.screenshot_shortcut, "PrintScreen");
    }
}
