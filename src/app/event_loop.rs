//! 【截图】【事件循环】等待输入和后台任务，调度局部重绘

use super::*;

pub(super) enum Exit {
    Finished,
}

/// 【截图】【阶段交接】处理 editor_state 与 overlay 的事件，返回退出原因
pub(super) fn run_overlay(
    editor_state: &mut EditorState,
    overlay: &mut Box<dyn ScreenOverlay>,
) -> crate::AppResult<Exit> {
    let mut dirty_mask: u32 = 0;
    let mut pacing = Pacing::new(editor_state.captures.len());
    // wayland on COSMIC unlike KDE doesn't immediately send pointer event
    let mut pointer_wait = Some(Instant::now() + POINTER_GRACE);

    let mut visibility = super::capture_visibility::Visibility::new(overlay.as_mut())?;
    loop {
        let (hidden, restored) = visibility.sync(editor_state, overlay.as_mut())?;
        if hidden {
            overlay.next_event(Some(Duration::from_millis(100)))?;
            continue;
        }
        if restored {
            pacing = Pacing::new(editor_state.captures.len());
            mark_all_dirty(&mut dirty_mask, editor_state.captures.len());
            editor_state.annotations_dirty = true;
        }
        let mut timeout = poll_timeout(editor_state);
        if let Some(left) = pacing
            .foreground_residency
            .timeout(Instant::now(), |monitor| {
                !is_dirty(dirty_mask, monitor) && !pacing.owes_to(monitor)
            })
        {
            timeout = Some(timeout.map_or(left, |timeout| timeout.min(left)));
        }
        if let Some(deadline) = pointer_wait {
            let left = deadline.saturating_duration_since(Instant::now());
            timeout = Some(timeout.map_or(left, |t| t.min(left)));
        }
        // wake up by the fallback even if no other event ever comes
        let waiting = (0..editor_state.captures.len())
            .any(|i| (is_dirty(dirty_mask, i) || pacing.owes_to(i)) && !overlay.ready(i));
        if waiting {
            let fallback = if cfg!(target_os = "windows") {
                Duration::from_millis(4)
            } else {
                FRAME_FALLBACK
            };
            timeout = Some(timeout.map_or(fallback, |t| t.min(fallback)));
        }
        poll_background_work(editor_state, &mut dirty_mask);

        let event = overlay.next_event(timeout)?;
        match event {
            OverlayEvent::EscapePressed if editor_state.selection_size.interacting() => {
                super::selection_size::keyboard::key(
                    editor_state,
                    Some(crate::keys::Chord {
                        key: crate::keys::Key::Escape,
                        mods: Default::default(),
                    }),
                    None,
                    &mut dirty_mask,
                );
            }
            OverlayEvent::EscapePressed => break,
            ev => {
                match ev {
                    OverlayEvent::PointerMove { .. } => pointer_wait = None,
                    OverlayEvent::Focus { monitor_idx } if pointer_wait.is_some() => {
                        editor_state.input.pointer.monitor_idx = monitor_idx;
                    }
                    _ => {}
                }
                handle_event(editor_state, ev, &mut dirty_mask);
                super::cursor_magnifier::sync(editor_state, &mut dirty_mask);
            }
        }
        super::annotation_selection::sync(editor_state, &mut dirty_mask);

        if pointer_wait.is_some_and(|deadline| Instant::now() >= deadline) {
            pointer_wait = None;
            panels::toolbar::update_toolbar(editor_state, &mut dirty_mask);
            apply_damage_rects(editor_state, &mut dirty_mask);
        }

        if editor_state.save_as_requested {
            editor_state.save_as_requested = false;
            overlay.suspend()?;
            visibility.pause();
            if let Some(path) = super::save_as::open(editor_state, overlay.as_mut())? {
                editor_state.saved_as = Some(path);
                return Ok(Exit::Finished);
            }
            // 1. 【截图另存为】【恢复重绘】表面已重建，旧帧回调和局部损坏不能跳过完整背景恢复
            pacing = Pacing::new(editor_state.captures.len());
            mark_all_dirty(&mut dirty_mask, editor_state.captures.len());
            editor_state.annotations_dirty = true;
            pointer_wait = None;
        }

        if editor_state.finish.is_some() || editor_state.cancel {
            break;
        }
        if !super::selection_size::popup::sync(editor_state, overlay.as_mut())? {
            super::text_menu_surface::sync(editor_state, overlay.as_mut(), &mut dirty_mask)?;
        }
        super::selection_size::field_clipboard::sync(editor_state, overlay.as_mut());
        super::text_input::sync(editor_state, overlay.as_mut(), &mut dirty_mask)?;

        overlay.set_cursor(input::compute_cursor(editor_state));
        tick_panels(editor_state, &mut dirty_mask);

        // pass only when someone can show it
        let drawable = (0..editor_state.captures.len())
            .any(|i| (is_dirty(dirty_mask, i) || pacing.owes_to(i)) && overlay.ready(i));
        if drawable {
            render_dirty_monitors(editor_state, overlay.as_mut(), dirty_mask, false, &mut pacing)?;
            clear_frame_state(editor_state, &mut dirty_mask, &pacing);
        }
        super::foreground_residency::reclaim(editor_state, &mut pacing, dirty_mask, Instant::now());
    }

    Ok(Exit::Finished)
}

/// system can't sleep waiting only for events, since we have animation and
/// input caret / panel ticks
pub(super) fn poll_timeout(editor_state: &EditorState) -> Option<Duration> {
    let is_animating = editor_state.toolbar.is_animating()
        || editor_state.action_toolbar.is_animating()
        || editor_state.color_popover.is_animating()
        || editor_state.arrow_popover.is_animating()
        || editor_state.line_popover.is_animating()
        || editor_state.filter_popover.is_animating()
        || editor_state.toasts.is_animating();
    let stepper_holding = editor_state.settings_panel.arrow_held.is_some()
        || editor_state
            .input
            .text_property_press
            .as_ref()
            .is_some_and(|press| press.page != 0);

    let mut timeout = if is_animating || stepper_holding {
        Some(anim::frame())
    } else {
        None
    };
    if let Some(deadline) = editor_state.text_size_history.deadline {
        let remaining = deadline.saturating_duration_since(Instant::now());
        timeout = Some(timeout.map_or(remaining, |other| other.min(remaining)));
    }
    if let Some(deadline) = editor_state.toasts.deadline() {
        let remaining = deadline.saturating_duration_since(Instant::now());
        timeout = Some(timeout.map_or(remaining, |other| other.min(remaining)));
    }
    if let Some(deadline) = editor_state.toolbar_tooltip.deadline() {
        let remaining = deadline.saturating_duration_since(Instant::now());
        timeout = Some(timeout.map_or(remaining, |other| other.min(remaining)));
    }
    if let Some(deadline) = editor_state
        .text_session
        .as_ref()
        .and_then(|session| session.caret.deadline())
    {
        let remaining = deadline.saturating_duration_since(Instant::now());
        timeout = Some(timeout.map_or(remaining, |other| other.min(remaining)));
    }
    if let Some(deadline) = editor_state.selection_size.caret.deadline() {
        let remaining = deadline.saturating_duration_since(Instant::now());
        timeout = Some(timeout.map_or(remaining, |other| other.min(remaining)));
    }
    timeout
}

pub(super) fn poll_background_work(editor_state: &mut EditorState, _dirty_mask: &mut u32) {
    if let Some(fonts) = editor_state.text.system_fonts.take_if(|f| f.is_finished())
        && let Ok(db) = fonts.join()
    {
        crate::fonts::add_system(&mut editor_state.text.font_system, db);
        editor_state.text.system_fonts_loaded = true;
    }
}

pub(super) fn handle_event(editor_state: &mut EditorState, ev: OverlayEvent, dirty_mask: &mut u32) {
    if super::selection_size::field_clipboard::event(editor_state, &ev, dirty_mask) {
        return;
    }
    match ev {
        OverlayEvent::ThemeChanged => super::theme_switch::refresh(editor_state, dirty_mask),
        OverlayEvent::PopupSerial(serial) => editor_state.input.popup_serial = Some(serial),
        ev @ (OverlayEvent::TextInputFocus(_)
        | OverlayEvent::TextInputLeave { .. }
        | OverlayEvent::TextInput(_)) => {
            super::text_input::event(editor_state, ev, dirty_mask);
        }
        OverlayEvent::Tick
        | OverlayEvent::PrimaryText { .. }
        | OverlayEvent::EscapePressed
        | OverlayEvent::FrameDone { .. } => {}
        OverlayEvent::Focus { monitor_idx } => {
            editor_state.input.keyboard_focus = Some(monitor_idx)
        }
        OverlayEvent::FocusLost { monitor_idx } => {
            panels::tooltip::close(editor_state, dirty_mask);
            super::selection_size::apply::commit(editor_state, dirty_mask);
            if editor_state.input.keyboard_focus == Some(monitor_idx) {
                editor_state.input.keyboard_focus = None;
            }
        }
        OverlayEvent::PointerMove {
            monitor_idx,
            x,
            y,
            history,
        } => {
            // 1. 【选区尺寸】【移动轨迹】极值先转换为全局坐标，移出后返回也必须终止平台双击候选
            for range in &history {
                if let Some(output) = editor_state.placements.get(range.monitor_idx).cloned() {
                    for point in [range.min, range.max] {
                        let point = (
                            f64::from(output.position.0) + point.0,
                            f64::from(output.position.1) + point.1,
                        );
                        editor_state.selection_size.clicks.moved(point);
                    }
                }
            }
            super::pointer_history::dispatch(editor_state, &history, monitor_idx, x, y, dirty_mask);
        }
        OverlayEvent::PointerButton {
            button,
            pressed,
            serial,
            timestamp,
        } => {
            let text_pointer = matches!(button, crate::types::MouseButton::Left)
                && (crate::tools::text::session_input::inside(editor_state)
                    || editor_state
                        .text_session
                        .as_ref()
                        .is_some_and(|session| session.dragging));
            if pressed {
                editor_state.input.popup_serial = serial;
            }
            editor_state.input.pointer_timestamp = timestamp;
            input::handle_pointer_button(editor_state, button, pressed, dirty_mask);
            editor_state.input.pointer_timestamp = None;
            if text_pointer {
                super::text_caret::pointer_activity(editor_state, Instant::now(), dirty_mask);
            }
        }
        OverlayEvent::Popup { id, event } => {
            if !super::selection_size::popup::event(
                editor_state,
                id,
                event.clone(),
                dirty_mask,
            ) {
                super::text_menu_surface::event(editor_state, id, event, dirty_mask)
            }
        }
        OverlayEvent::Key { chord, text } => {
            input::handle_key(editor_state, chord, text, dirty_mask);
            super::text_caret::activity(editor_state, dirty_mask);
        }
        OverlayEvent::ModifiersChanged { ctrl, shift } => {
            input::handle_modifiers(editor_state, ctrl, shift, dirty_mask);
        }
        OverlayEvent::Scroll(event) => {
            input::handle_axis_scroll(editor_state, event, dirty_mask);
        }
    }
    super::selection_size::panels::update(editor_state, dirty_mask);
}

/// tick animation
pub(super) fn tick_panels(editor_state: &mut EditorState, dirty_mask: &mut u32) {
    super::selection_size::caret::tick(editor_state, Instant::now(), dirty_mask);
    super::text_caret::tick(editor_state, Instant::now(), dirty_mask);
    editor_state.tick_text_size_wheel(Instant::now());
    panels::text::properties::tick(editor_state, Instant::now(), dirty_mask);
    tick_panel_animation(
        &mut editor_state.action_toolbar,
        &mut editor_state.damage_rects,
        dirty_mask,
    );
    tick_panel_animation(
        &mut editor_state.toolbar,
        &mut editor_state.damage_rects,
        dirty_mask,
    );
    tick_panel_animation(
        &mut editor_state.color_popover,
        &mut editor_state.damage_rects,
        dirty_mask,
    );
    tick_panel_animation(
        &mut editor_state.arrow_popover,
        &mut editor_state.damage_rects,
        dirty_mask,
    );
    tick_panel_animation(
        &mut editor_state.line_popover,
        &mut editor_state.damage_rects,
        dirty_mask,
    );
    tick_panel_animation(
        &mut editor_state.filter_popover,
        &mut editor_state.damage_rects,
        dirty_mask,
    );
    panels::settings::tick_stepper_arrow_hold(editor_state, dirty_mask);
    panels::tooltip::tick(editor_state, Instant::now(), dirty_mask);

    let toast_place = {
        let idx = editor_state.input.pointer.monitor_idx;
        let placement = &editor_state.placements[idx];
        let scene = panels::avoidance::collect(
            editor_state,
            idx,
            panels::avoidance::CollectOptions {
                include_pointer: true,
                pointer_radius: 18.0,
                ..panels::avoidance::CollectOptions::ui_and_annotations()
            },
        );
        let mut avoid = scene.annotations;
        avoid.extend(scene.ui_panels);
        if let Some(pointer) = scene.pointer {
            avoid.push(pointer);
        }
        crate::ui::toast::ToastPlace {
            monitor_idx: idx,
            size: (placement.size.0 as f32, placement.size.1 as f32),
            focus: editor_state
                .selection
                .zone
                .as_ref()
                .and_then(|zone| global_selection_to_local(zone, placement)),
            avoid,
        }
    };
    editor_state
        .toasts
        .tick(toast_place, &mut editor_state.damage_rects, dirty_mask);

    if editor_state.toolbar.is_animating()
        || editor_state.action_toolbar.is_animating()
        || editor_state.color_popover.is_animating()
        || editor_state.arrow_popover.is_animating()
        || editor_state.line_popover.is_animating()
        || editor_state.filter_popover.is_animating()
    {
        if editor_state.settings_panel.visible {
            panels::settings::update_settings_panel(editor_state, dirty_mask);
        }
        panels::text::font_popup::update(editor_state, dirty_mask);
        if editor_state.color_popover.is_visible() {
            panels::color::update_color_popover(editor_state, dirty_mask);
        }
        if editor_state.arrow_popover.is_visible() || editor_state.line_popover.is_visible() {
            panels::line::update(editor_state, dirty_mask);
        }
        if editor_state.filter_popover.is_visible() {
            panels::filter::update(editor_state, dirty_mask);
        }
    }
}
