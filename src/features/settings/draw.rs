//! 【应用设置】【界面绘制】左侧分类、可滚动设置列表、状态栏与下拉浮层的纯软件渲染

use super::model::{Control, RowId, Tab, rows_for};
use crate::{
    renderer::{Painter, text::TextStyle},
    theme::{Rgba, window::Palette},
    ui::{controls, icons},
};
use cosmic_text::Weight;
use tiny_skia::{PathBuilder, Pixmap, Rect};

pub(super) const WINDOW_DEFAULT: (u32, u32) = (660, 520);
pub(super) const WINDOW_MIN: (u32, u32) = (560, 420);
pub(super) const HEADER_H: f32 = 46.0;
const SIDEBAR_W: f32 = 148.0;
const FOOTER_H: f32 = 36.0;
const PAD: f32 = 16.0;
const ROW_H: f32 = 46.0;
const CONTROL_W: f32 = 228.0;
const CONTROL_H: f32 = 28.0;
const STEPPER_BTN_W: f32 = 28.0;
const STATUS_GAP: f32 = 12.0;
const STATUS_H: f32 = 68.0;

pub(super) const SETTINGS_SVG: &str = include_str!("../../../assets/icons/mini-shot/settings.svg");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HoverTarget {
    Close,
    Tab(usize),
    Control(RowId),
    Segment(RowId, usize),
    StepperMinus(RowId),
    StepperPlus(RowId),
}

#[derive(Clone, Copy)]
pub(super) struct Layout {
    pub size: (u32, u32),
}

impl Layout {
    pub fn close_button(self) -> Rect {
        Rect::from_xywh((self.size.0 as f32 - 38.0).max(0.0), 9.0, 28.0, 28.0).unwrap()
    }

    pub fn sidebar(self) -> Rect {
        let h = (self.size.1 as f32 - HEADER_H - FOOTER_H).max(1.0);
        Rect::from_xywh(0.0, HEADER_H, SIDEBAR_W, h).unwrap()
    }

    pub fn tab(self, index: usize) -> Rect {
        Rect::from_xywh(
            10.0,
            HEADER_H + 12.0 + index as f32 * 40.0,
            SIDEBAR_W - 20.0,
            34.0,
        )
        .unwrap()
    }

    pub fn viewport(self) -> Rect {
        let w = (self.size.0 as f32 - SIDEBAR_W).max(1.0);
        let h = (self.size.1 as f32 - HEADER_H - FOOTER_H).max(1.0);
        Rect::from_xywh(SIDEBAR_W, HEADER_H, w, h).unwrap()
    }

    pub fn footer(self) -> Rect {
        let w = (self.size.0 as f32).max(1.0);
        Rect::from_xywh(0.0, (self.size.1 as f32 - FOOTER_H).max(0.0), w, FOOTER_H).unwrap()
    }

    pub fn row(self, index: usize, scroll_y: f32) -> Rect {
        let w = (self.size.0 as f32 - SIDEBAR_W - PAD * 2.0 - 8.0).max(1.0);
        Rect::from_xywh(
            SIDEBAR_W + PAD,
            HEADER_H + 8.0 + index as f32 * ROW_H - scroll_y,
            w,
            ROW_H,
        )
        .unwrap()
    }

    pub fn control(row: Rect) -> Rect {
        let cw = CONTROL_W.min((row.width() * 0.56).max(140.0));
        Rect::from_xywh(
            row.right() - cw,
            row.top() + (row.height() - CONTROL_H) * 0.5,
            cw,
            CONTROL_H,
        )
        .unwrap()
    }

    pub fn stepper_buttons(control: Rect) -> (Rect, Rect) {
        let minus =
            Rect::from_xywh(control.left(), control.top(), STEPPER_BTN_W, control.height())
                .unwrap();
        let plus = Rect::from_xywh(
            control.right() - STEPPER_BTN_W,
            control.top(),
            STEPPER_BTN_W,
            control.height(),
        )
        .unwrap();
        (minus, plus)
    }

    pub fn text_inner(control: Rect) -> Rect {
        Rect::from_xywh(
            control.left() + 8.0,
            control.top() + 3.0,
            (control.width() - 16.0).max(1.0),
            (control.height() - 6.0).max(1.0),
        )
        .unwrap()
    }

    pub fn status_box(self, row_count: usize, scroll_y: f32) -> Rect {
        let w = (self.size.0 as f32 - SIDEBAR_W - PAD * 2.0 - 8.0).max(1.0);
        Rect::from_xywh(
            SIDEBAR_W + PAD,
            HEADER_H + 8.0 + row_count as f32 * ROW_H + STATUS_GAP - scroll_y,
            w,
            STATUS_H,
        )
        .unwrap()
    }

    pub fn content_height(tab: Tab) -> f32 {
        let rows = rows_for(tab).len() as f32 * ROW_H + 16.0;
        if tab == Tab::General {
            rows + STATUS_GAP + STATUS_H
        } else {
            rows
        }
    }

    pub fn max_scroll(self, tab: Tab) -> f32 {
        (Self::content_height(tab) - self.viewport().height()).max(0.0)
    }

    fn to_viewport(self, rect: Rect) -> Rect {
        let vp = self.viewport();
        Rect::from_xywh(
            rect.left() - vp.left(),
            rect.top() - vp.top(),
            rect.width(),
            rect.height(),
        )
        .unwrap()
    }
}

/// 【应用设置】【坐标命中】按 rect 和 point 判断点是否位于矩形内
pub(super) fn contains(rect: Rect, point: (f64, f64)) -> bool {
    point.0 >= f64::from(rect.left())
        && point.0 < f64::from(rect.right())
        && point.1 >= f64::from(rect.top())
        && point.1 < f64::from(rect.bottom())
}

/// 【应用设置】【直边填充】在 painter 中按 rect 和 color 绘制直角矩形（分割线/底板）
fn fill_rect(painter: &mut Painter<'_>, rect: Rect, color: Rgba) {
    painter.fill_path(&PathBuilder::from_rect(rect), color);
}

/// 【应用设置】【步进控件】绘制左右加减按钮与居中当前值
fn draw_stepper(
    painter: &mut Painter<'_>,
    control: Rect,
    text: &str,
    minus_hovered: bool,
    plus_hovered: bool,
    can_minus: bool,
    can_plus: bool,
) {
    let palette = Palette::current();
    controls::frame(painter, control, palette.base, palette.border, 6.0);
    let (minus, plus) = Layout::stepper_buttons(control);
    let draw_btn = |painter: &mut Painter<'_>, btn: Rect, glyph: &str, hovered: bool, on: bool| {
        if hovered && on {
            painter.fill_rounded(btn, 5.0, palette.alternate);
        }
        painter.text(
            btn,
            glyph,
            TextStyle::new(14.0, if on { palette.text } else { palette.muted })
                .center()
                .weight(Weight::MEDIUM),
        );
    };
    draw_btn(painter, minus, "-", minus_hovered, can_minus);
    draw_btn(painter, plus, "+", plus_hovered, can_plus);
    if let Some(sep_l) = Rect::from_xywh(minus.right(), control.top() + 5.0, 1.0, control.height() - 10.0) {
        fill_rect(painter, sep_l, palette.border);
    }
    if let Some(sep_r) = Rect::from_xywh(plus.left() - 1.0, control.top() + 5.0, 1.0, control.height() - 10.0) {
        fill_rect(painter, sep_r, palette.border);
    }
    let center = Rect::from_xywh(
        minus.right() + 2.0,
        control.top(),
        (plus.left() - minus.right() - 4.0).max(1.0),
        control.height(),
    )
    .unwrap();
    painter.text(center, text, TextStyle::new(12.0, palette.text).center());
}

/// 【应用设置】【窗口绘制】绘制头部、侧栏、可滚动设置列表、状态卡片、底栏与浮层菜单
pub(super) fn draw(state: &mut super::SettingsWindow, canvas: &mut Pixmap, scale: f32) {
    let palette = Palette::current();
    let chinese = state.chinese();
    let layout = Layout { size: state.size };
    let w = state.size.0 as f32;
    let viewport_rect = layout.viewport();

    canvas.fill(palette.window.color());

    // 1. 先在独立视口画布中绘制可滚动内容，保证滚出区域不会覆盖标题栏和底栏
    let vp_pw = (viewport_rect.width() * scale).round().max(1.0) as u32;
    let vp_ph = (viewport_rect.height() * scale).round().max(1.0) as u32;
    if state
        .viewport_cache
        .as_ref()
        .is_none_or(|pix| pix.width() != vp_pw || pix.height() != vp_ph)
    {
        state.viewport_cache = Pixmap::new(vp_pw, vp_ph);
    }
    if let Some(mut vp_pixmap) = state.viewport_cache.take() {
        vp_pixmap.fill(palette.base.color());
        let rows = rows_for(state.tab);
        for (index, &row_id) in rows.iter().enumerate() {
            let win_row = layout.row(index, state.scroll_y);
            let local_row = layout.to_viewport(win_row);
            if local_row.bottom() < 0.0 || local_row.top() > viewport_rect.height() {
                continue;
            }
            let local_ctrl = Layout::control(local_row);
            {
                let mut vp_painter = Painter::new(&mut vp_pixmap)
                    .with_scale(scale)
                    .with_text(&mut state.fonts, &mut state.cache)
                    .with_icons(&state.icons);

                // 分隔线
                if let Some(div) = Rect::from_xywh(
                    local_row.left(),
                    local_row.bottom() - 1.0,
                    local_row.width(),
                    1.0,
                ) {
                    fill_rect(&mut vp_painter, div, palette.border.with_alpha(120));
                }

                // 左侧名称
                let label_w = (local_ctrl.left() - local_row.left() - 12.0).max(40.0);
                let label = controls::fit_label(
                    &mut vp_painter,
                    row_id.label(chinese),
                    12.5,
                    label_w,
                );
                vp_painter.text(
                    Rect::from_xywh(local_row.left(), local_row.top(), label_w, local_row.height())
                        .unwrap(),
                    &label,
                    TextStyle::new(12.5, palette.text),
                );

                // 右侧控件
                match row_id.control(&state.config, chinese) {
                    Control::Switch { checked, .. } => {
                        let hovered = state.hovered == Some(HoverTarget::Control(row_id));
                        controls::switch(&mut vp_painter, local_ctrl, checked, hovered);
                    }
                    Control::Segmented {
                        labels, selected, ..
                    } => {
                        let hovered = match state.hovered {
                            Some(HoverTarget::Segment(r, i)) if r == row_id => Some(i),
                            _ => None,
                        };
                        controls::segmented(
                            &mut vp_painter,
                            local_ctrl,
                            &labels,
                            Some(selected),
                            hovered,
                            true,
                        );
                    }
                    Control::Select {
                        labels, selected, ..
                    } => {
                        let hovered = state.hovered == Some(HoverTarget::Control(row_id));
                        let expanded = state
                            .choice
                            .as_ref()
                            .is_some_and(|c| c.row == row_id);
                        let label = labels.get(selected).map_or("", String::as_str);
                        controls::select(&mut vp_painter, local_ctrl, label, hovered, expanded, true);
                    }
                    Control::Stepper {
                        value,
                        min,
                        max,
                        unit,
                        ..
                    } => {
                        let minus_hovered =
                            state.hovered == Some(HoverTarget::StepperMinus(row_id));
                        let plus_hovered =
                            state.hovered == Some(HoverTarget::StepperPlus(row_id));
                        let text = format!("{value} {unit}");
                        draw_stepper(
                            &mut vp_painter,
                            local_ctrl,
                            &text,
                            minus_hovered,
                            plus_hovered,
                            value > min,
                            value < max,
                        );
                    }
                    Control::Shortcut { value, .. } => {
                        let recording = state.recording_shortcut == Some(row_id);
                        let hovered = state.hovered == Some(HoverTarget::Control(row_id));
                        let fill = if recording {
                            palette.pressed
                        } else {
                            palette.base
                        };
                        let stroke = if recording || hovered {
                            palette.accent
                        } else {
                            palette.border
                        };
                        controls::frame(&mut vp_painter, local_ctrl, fill, stroke, 6.0);
                        let (display, color, weight) = if recording {
                            (
                                if chinese {
                                    "请按下快捷键..."
                                } else {
                                    "Press keys..."
                                },
                                palette.accent,
                                Weight::MEDIUM,
                            )
                        } else if value.trim().is_empty() {
                            (
                                if chinese { "未设置" } else { "Not set" },
                                palette.muted,
                                Weight::NORMAL,
                            )
                        } else {
                            (value.as_str(), palette.text, Weight::MEDIUM)
                        };
                        let fitted = controls::fit_label(
                            &mut vp_painter,
                            display,
                            12.0,
                            (local_ctrl.width() - 16.0).max(20.0),
                        );
                        vp_painter.text(
                            local_ctrl,
                            &fitted,
                            TextStyle::new(12.0, color).center().weight(weight),
                        );
                    }
                    Control::Text(field_id) => {
                        let focused = state.active_field == Some(field_id);
                        let hovered = state.hovered == Some(HoverTarget::Control(row_id));
                        controls::frame(
                            &mut vp_painter,
                            local_ctrl,
                            palette.base,
                            if focused || hovered {
                                palette.accent
                            } else {
                                palette.border
                            },
                            6.0,
                        );
                    }
                }
            }

            // 单行文本字段在释出 Painter 借用后绘制到 vp_pixmap
            if let Control::Text(field_id) = row_id.control(&state.config, chinese)
                && let Some(field) = state.fields.get_mut(&field_id)
            {
                let inner = Layout::text_inner(local_ctrl);
                let focused = state.active_field == Some(field_id);
                field.draw(
                    &mut state.fonts,
                    &mut state.cache,
                    &mut vp_pixmap,
                    inner,
                    scale,
                    focused,
                );
            }
        }

        // 常规页底部托盘/快捷键状态卡
        if state.tab == Tab::General {
            let local_box = layout.to_viewport(layout.status_box(rows.len(), state.scroll_y));
            if local_box.bottom() >= 0.0 && local_box.top() <= viewport_rect.height() {
                let mut vp_painter = Painter::new(&mut vp_pixmap)
                    .with_scale(scale)
                    .with_text(&mut state.fonts, &mut state.cache);
                controls::frame(&mut vp_painter, local_box, palette.window, palette.border, 8.0);
                let tray_text = format!(
                    "{}: {}",
                    if chinese { "托盘状态" } else { "Tray" },
                    state.desktop_status.tray.label(chinese)
                );
                let key_text = format!(
                    "{}: {}",
                    if chinese {
                        "快捷键状态"
                    } else {
                        "Shortcuts"
                    },
                    state.desktop_status.shortcuts.label(chinese)
                );
                let line1 = controls::fit_label(&mut vp_painter, &tray_text, 11.5, local_box.width() - 24.0);
                let line2 = controls::fit_label(&mut vp_painter, &key_text, 11.5, local_box.width() - 24.0);
                vp_painter.text(
                    Rect::from_xywh(local_box.left() + 12.0, local_box.top() + 8.0, local_box.width() - 24.0, 24.0)
                        .unwrap(),
                    &line1,
                    TextStyle::new(11.5, palette.muted),
                );
                vp_painter.text(
                    Rect::from_xywh(local_box.left() + 12.0, local_box.top() + 34.0, local_box.width() - 24.0, 24.0)
                        .unwrap(),
                    &line2,
                    TextStyle::new(11.5, palette.muted),
                );
            }
        }

        // 滚动条滑块
        let max_scroll = layout.max_scroll(state.tab);
        if max_scroll > 0.0 {
            let content_h = Layout::content_height(state.tab);
            let vp_h = viewport_rect.height();
            let track_h = (vp_h - 8.0).max(1.0);
            let thumb_h = (track_h * vp_h / content_h).max(24.0).min(track_h);
            let thumb_y = 4.0 + (track_h - thumb_h) * (state.scroll_y / max_scroll).clamp(0.0, 1.0);
            if let Some(thumb) = Rect::from_xywh(viewport_rect.width() - 8.0, thumb_y, 4.0, thumb_h) {
                let mut vp_painter = Painter::new(&mut vp_pixmap).with_scale(scale);
                vp_painter.fill_rounded(thumb, 2.0, palette.border);
            }
        }

        {
            let mut painter = Painter::new(canvas).with_scale(scale);
            painter.draw_pixmap(
                (viewport_rect.left() * scale).round() as i32,
                (viewport_rect.top() * scale).round() as i32,
                &vp_pixmap,
            );
        }
        state.viewport_cache = Some(vp_pixmap);
    }

    // 2. 绘制标题栏、侧栏、底栏与弹出菜单
    {
        let mut painter = Painter::new(canvas)
            .with_scale(scale)
            .with_text(&mut state.fonts, &mut state.cache)
            .with_icons(&state.icons);

        // 标题栏
        painter.icon(SETTINGS_SVG, 16.0, 16.0, (HEADER_H - 16.0) * 0.5, palette.accent);
        painter.text(
            Rect::from_xywh(40.0, 0.0, (w - 90.0).max(40.0), HEADER_H).unwrap(),
            if chinese { "设置" } else { "Settings" },
            TextStyle::new(14.0, palette.text).weight(Weight::SEMIBOLD),
        );
        let close = layout.close_button();
        if state.hovered == Some(HoverTarget::Close) {
            painter.fill_rounded(close, 6.0, palette.alternate);
        }
        painter.icon(
            icons::CLOSE,
            12.0,
            close.left() + (close.width() - 12.0) * 0.5,
            close.top() + (close.height() - 12.0) * 0.5,
            if state.hovered == Some(HoverTarget::Close) {
                palette.text
            } else {
                palette.muted
            },
        );
        if let Some(div) = Rect::from_xywh(0.0, HEADER_H - 1.0, w, 1.0) {
            fill_rect(&mut painter, div, palette.border);
        }

        // 侧栏
        let sidebar = layout.sidebar();
        if let Some(sep) = Rect::from_xywh(sidebar.right() - 1.0, sidebar.top(), 1.0, sidebar.height())
        {
            fill_rect(&mut painter, sep, palette.border);
        }
        for (index, &tab) in Tab::ALL.iter().enumerate() {
            let rect = layout.tab(index);
            let active = state.tab == tab;
            let hovered = state.hovered == Some(HoverTarget::Tab(index));
            if active {
                controls::frame(&mut painter, rect, palette.pressed, palette.accent, 6.0);
            } else if hovered {
                painter.fill_rounded(rect, 6.0, palette.alternate);
            }
            let style = TextStyle::new(12.5, palette.text).weight(if active {
                Weight::SEMIBOLD
            } else {
                Weight::NORMAL
            });
            painter.text(
                Rect::from_xywh(rect.left() + 12.0, rect.top(), rect.width() - 16.0, rect.height())
                    .unwrap(),
                tab.label(chinese),
                style,
            );
        }

        // 底栏
        let footer = layout.footer();
        if let Some(div) = Rect::from_xywh(0.0, footer.top(), w, 1.0) {
            fill_rect(&mut painter, div, palette.border);
        }
        let version = concat!("v", env!("CARGO_PKG_VERSION"));
        let version_w = painter.measure(version, 11.0) + 8.0;
        let msg_max_w = (footer.width() - version_w - 32.0).max(40.0);
        let (msg_text, msg_color) = if let Some(err) = &state.error {
            (err.as_str(), palette.error)
        } else if let Some(notice) = &state.notice {
            (notice.as_str(), palette.accent)
        } else {
            (state.config_display.as_str(), palette.muted)
        };
        let fitted = controls::fit_label(&mut painter, msg_text, 11.0, msg_max_w);
        painter.text(
            Rect::from_xywh(16.0, footer.top(), msg_max_w, footer.height()).unwrap(),
            &fitted,
            TextStyle::new(11.0, msg_color),
        );
        painter.text(
            Rect::from_xywh(
                footer.right() - version_w - 12.0,
                footer.top(),
                version_w,
                footer.height(),
            )
            .unwrap(),
            version,
            TextStyle::new(11.0, palette.muted),
        );

        // 下拉菜单浮层（最后绘制于最上层）
        if let Some(choice) = &state.choice {
            choice.menu.draw(&mut painter, state.size);
        }
    }

    crate::ui::window_frame::draw(canvas, scale);
}
