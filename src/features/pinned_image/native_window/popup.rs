//! 【原生贴图】【菜单交互】菜单绘制和按下释放事务绑定稳定菜单身份

use super::*;

pub(super) struct Menu {
    id: u64,
    anchor: (f32, f32),
    hovered: Option<usize>,
    armed: Option<usize>,
    frame: Option<Pixmap>,
    changed: bool,
    mode: crate::theme::Mode,
    scale: f32,
}

impl Menu {
    fn hit(&self, position: (f64, f64)) -> Option<usize> {
        menu::hit(position)
    }
}

impl Pin {
    pub(super) fn open_menu(&mut self) {
        self.next_menu = self.next_menu.wrapping_add(1);
        self.menu = Some(Menu {
            id: self.next_menu,
            anchor: self.menu_anchor,
            hovered: None,
            armed: None,
            frame: None,
            changed: true,
            mode: crate::theme::Mode::current(),
            scale: 0.0,
        });
    }

    pub(super) fn menu_id(&self) -> Option<u64> {
        self.menu.as_ref().map(|menu| menu.id)
    }

    fn availability(&self) -> Vec<bool> {
        menu::ITEMS
            .iter()
            .map(|item| item.action.is_some_and(|action| self.enabled(action)))
            .collect()
    }

    pub(super) fn menu_frame(&mut self, scale: f32) -> Option<PopupFrame<'_>> {
        let available = self.availability();
        let popup = self.menu.as_mut()?;
        if !popup.changed && popup.mode == crate::theme::Mode::current() && popup.scale == scale {
            return None;
        }
        popup.changed = false;
        popup.mode = crate::theme::Mode::current();
        popup.scale = scale;
        let size = (menu::WIDTH, menu::height());
        let pixel_size = (
            (size.0 as f32 * scale).ceil() as u32,
            (size.1 as f32 * scale).ceil() as u32,
        );
        let mut frame = Pixmap::new(pixel_size.0, pixel_size.1)?;
        let language = crate::ui::language::Language::current();
        let rows = menu::ITEMS
            .iter()
            .enumerate()
            .map(|(index, item)| Row {
                label: language.text(item.label).into(),
                enabled: available[index],
                checked: matches!(
                    item.action,
                    Some(PinAction::AlwaysOnTop) if self.top_supported && self.image.always_on_top
                ),
                danger: item.action == Some(PinAction::Close),
                submenu: false,
            })
            .collect::<Vec<_>>();
        menu_draw::draw(
            &mut frame,
            &rows,
            popup.hovered,
            size,
            scale,
            &mut self.fonts,
            &mut self.cache,
            &self.icons,
        );
        popup.frame = Some(frame);
        Some(PopupFrame {
            id: popup.id,
            monitor_idx: 0,
            serial: None,
            anchor: popup.anchor,
            size,
            scale,
            pixels: popup.frame.as_ref()?.data(),
            pixel_size,
        })
    }

    pub(super) fn menu_event(&mut self, id: u64, event: PopupEvent) -> WindowPopupAction {
        if self.menu_id() != Some(id) {
            return WindowPopupAction::None;
        }
        let available = self.availability();
        let popup = self.menu.as_mut().unwrap();
        popup.changed = true;
        match event {
            PopupEvent::Pointer { x, y } => popup.hovered = popup.hit((x, y)),
            PopupEvent::Leave => popup.hovered = None,
            PopupEvent::Button {
                x,
                y,
                pressed,
                button: crate::types::MouseButton::Left,
            } => {
                let hit = popup.hit((x, y)).filter(|index| available[*index]);
                if pressed {
                    popup.armed = hit;
                } else if hit.is_some() && popup.armed.take() == hit {
                    return WindowPopupAction::Activate(hit.unwrap());
                }
            }
            PopupEvent::Closed => return WindowPopupAction::Close,
            PopupEvent::Key {
                chord: Some(chord), ..
            } => {
                use crate::keys::Key;
                popup.armed = None;
                let choices = available
                    .iter()
                    .enumerate()
                    .filter_map(|(index, enabled)| enabled.then_some(index))
                    .collect::<Vec<_>>();
                match chord.key {
                    Key::Escape => return WindowPopupAction::Close,
                    Key::Enter | Key::Space | Key::Right => {
                        if let Some(index) = popup.hovered.filter(|index| available[*index]) {
                            return WindowPopupAction::Activate(index);
                        }
                    }
                    Key::Home => popup.hovered = choices.first().copied(),
                    Key::End => popup.hovered = choices.last().copied(),
                    Key::Up | Key::Down if !choices.is_empty() => {
                        let current = popup
                            .hovered
                            .and_then(|hovered| choices.iter().position(|index| *index == hovered));
                        let index = if chord.key == Key::Down {
                            current.map_or(0, |index| (index + 1) % choices.len())
                        } else {
                            current.map_or(choices.len() - 1, |index| {
                                (index + choices.len() - 1) % choices.len()
                            })
                        };
                        popup.hovered = Some(choices[index]);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        WindowPopupAction::Redraw
    }

    pub(super) fn menu_closed(&mut self, id: u64, index: Option<usize>) -> WindowAction {
        if self.menu_id() != Some(id) {
            return WindowAction::None;
        }
        let _popup = self.menu.take().unwrap();
        let Some(index) = index else {
            return WindowAction::Redraw;
        };
        let result = if let Some(action) = menu::ITEMS.get(index).and_then(|item| item.action) {
            self.action(action)
        } else {
            Ok(WindowAction::None)
        };
        match result {
            Ok(action) => action,
            Err(error) => {
                self.feedback.error(&error.to_string());
                WindowAction::Redraw
            }
        }
    }
}
