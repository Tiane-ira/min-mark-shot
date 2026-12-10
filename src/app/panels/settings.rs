//! 【属性面板】【面板同步】管理可见控件、位置与悬停，不承担数值编辑

mod actions;
mod stepper;
mod values;
pub(crate) use stepper::live_apply_stepper_field;

pub use actions::run_settings_action;
pub use stepper::{
    apply_stepper_arrow_step, commit_stepper_text_edit, handle_settings_key_press,
    handle_settings_text_input, handle_stepper_scroll, sync_stepper_edit_text,
    tick_stepper_arrow_hold,
};
pub use values::{apply_toggle_field, current_color, current_outline_color, swatch_color};

use super::color::close_color_popover;
use crate::editor::EditorState;
use crate::editor::edits::active_annotation_idx;
use crate::tools::Tool;
use crate::types::AnnotationShape;
use crate::ui::color_popover::ColorTarget;
use crate::ui::panel::{UiPanel, sync_panel_hover, sync_panel_rect};
use crate::ui::settings_panel::{
    SettingsSource, SettingsWidget, ToggleField, compute_settings_placement,
    widgets_for_annotation, widgets_for_tool,
};
use stepper::format_stepper_number;
pub(crate) use values::stepper_value;

/// 【属性面板】【面板同步】根据 editor_state 同步属性内容与可见位置；dirty_mask 返回重绘显示器，无返回值
pub fn update_settings_panel(editor_state: &mut EditorState, dirty_mask: &mut u32) {
    crate::editor::text_session::sync_style(editor_state, dirty_mask);
    if editor_state
        .text_session
        .as_ref()
        .is_some_and(|session| session.properties_hidden)
    {
        let old = editor_state.settings_panel.rect();
        editor_state.settings_panel.visible = false;
        if let Some(rect) = old {
            crate::ui::panel::emit_panel_damage(
                rect,
                editor_state.settings_panel.monitor_idx,
                &mut editor_state.damage_rects,
                dirty_mask,
            );
        }
        return;
    }
    let filter_mode = crate::editor::filter_edits::current_mode(editor_state);
    if editor_state.settings_panel.filter_mode != filter_mode {
        editor_state.settings_panel.filter_mode = filter_mode;
        editor_state.settings_panel.dirty = true;
    }
    let arrow_style = crate::editor::line_edits::current_head(editor_state);
    let line_style = crate::editor::line_edits::current_style(editor_state);
    if editor_state.settings_panel.arrow_style != arrow_style
        || editor_state.settings_panel.line_style != line_style
    {
        editor_state.settings_panel.arrow_style = arrow_style;
        editor_state.settings_panel.line_style = line_style;
        editor_state.settings_panel.dirty = true;
    }
    let ann_idx = active_annotation_idx(editor_state);
    let selected_ann = ann_idx.and_then(|i| editor_state.annotations.get(i));
    editor_state.settings_panel.text_background = match selected_ann.map(|ann| &ann.shape) {
        Some(AnnotationShape::Text { appearance, .. }) => appearance.background,
        _ => editor_state.tool_settings.text_background,
    };

    let new_source = match selected_ann {
        Some(ann) => SettingsSource::Annotation(ann.id),
        None => SettingsSource::Tool(editor_state.selected_tool),
    };

    let mut new_widgets = match new_source {
        SettingsSource::Annotation(_) => selected_ann.map_or(&[][..], widgets_for_annotation),
        SettingsSource::Tool(tool) => widgets_for_tool(tool),
    };
    let text = matches!(
        selected_ann.map(|ann| &ann.shape),
        Some(AnnotationShape::Text { .. })
    ) || (selected_ann.is_none() && editor_state.selected_tool == Tool::Text);
    let hide_radius = match selected_ann.map(|annotation| &annotation.shape) {
        Some(AnnotationShape::Redact { filter }) => {
            filter.mode == crate::features::filter::FilterMode::FocusEllipse
        }
        None if editor_state.selected_tool == Tool::Redact => {
            editor_state.tool_settings.filter_mode
                == crate::features::filter::FilterMode::FocusEllipse
        }
        _ => false,
    };
    if hide_radius
        && matches!(
            new_widgets.last(),
            Some(SettingsWidget::Stepper {
                range: crate::ui::settings_panel::StepperRange::CornerRadius,
                ..
            })
        )
    {
        new_widgets = &new_widgets[..new_widgets.len() - 1];
    }
    let available_width = crate::ui::settings_panel::available_width(editor_state);
    let text_layout = text.then(|| {
        crate::ui::text_properties::layout::TextLayout::new(
            crate::ui::toolbar::metrics::button(false),
            crate::ui::toolbar::metrics::font(),
            crate::ui::toolbar::metrics::icon(),
            selected_ann.is_some() && editor_state.selected_tool == Tool::Pick,
        )
        .fit(available_width)
    });
    if text_layout.is_some_and(|layout| layout.controls[5].is_some()) {
        new_widgets = crate::ui::settings_panel::TEXT_EDIT_WIDGETS;
    }
    let layout_changed = editor_state.settings_panel.text_layout != text_layout
        || editor_state.settings_panel.widgets.len() != new_widgets.len();
    editor_state.settings_panel.text_layout = text_layout;
    editor_state.settings_panel.text_points = selected_ann
        .and_then(|ann| match &ann.shape {
            AnnotationShape::Text { font_size, .. } => Some(*font_size),
            _ => None,
        })
        .unwrap_or(editor_state.tool_settings.font_size);
    editor_state.settings_panel.text_alpha = (selected_ann
        .map_or(editor_state.tool_settings.color, |ann| ann.color)
        .alpha()
        * 100.0)
        .round() as i32;
    let source_changed = editor_state.settings_panel.active_source != Some(new_source);

    let old_rect = editor_state.settings_panel.rect();
    let old_monitor = editor_state.settings_panel.monitor_idx;

    if source_changed || layout_changed {
        editor_state.settings_panel.widgets = new_widgets;
        editor_state.settings_panel.active_source = Some(new_source);
        editor_state.settings_panel.size.0 = editor_state.settings_panel.width();
        editor_state.settings_panel.size = text_layout.map_or(
            (
                editor_state.settings_panel.size.0,
                crate::ui::toolbar::metrics::properties_height(),
            ),
            |layout| layout.size,
        );
        editor_state.settings_panel.fields.values.clear();
    }

    let widgets = editor_state.settings_panel.widgets;
    for (idx, widget) in widgets.iter().enumerate() {
        match widget {
            SettingsWidget::Stepper { range, .. } => {
                let value = stepper_value(editor_state, *range);
                editor_state
                    .settings_panel
                    .sync_value(idx, format_stepper_number(value, *range));
            }
            SettingsWidget::Toggle { field, .. } => {
                let value = match selected_ann {
                    Some(ann) => match (&ann.shape, field) {
                        (AnnotationShape::Arrow { style, .. }, ToggleField::ArrowBidirectional) => {
                            style.bidirectional
                        }
                        (AnnotationShape::Arrow { style, .. }, ToggleField::ArrowPointedTail) => {
                            style.tail == crate::features::arrow::ArrowTail::Pointed
                        }
                        (AnnotationShape::Arrow { style, .. }, ToggleField::ArrowRoundedTail) => {
                            style.tail == crate::features::arrow::ArrowTail::Rounded
                        }
                        (AnnotationShape::Rectangle { fixed_ratio, .. }, ToggleField::FixedRatio) => {
                            *fixed_ratio
                        }
                        (AnnotationShape::Text { bold, .. }, ToggleField::Bold) => *bold,
                        (AnnotationShape::Text { italic, .. }, ToggleField::Italic) => *italic,
                        (AnnotationShape::Text { outline, .. }, ToggleField::Outline) => {
                            outline.is_some()
                        }
                        (AnnotationShape::Rectangle { filled, .. }, ToggleField::Fill) => *filled,
                        _ => false,
                    },
                    None => match field {
                        ToggleField::ArrowBidirectional => {
                            editor_state.tool_settings.arrow_style.bidirectional
                        }
                        ToggleField::ArrowPointedTail => {
                            editor_state.tool_settings.arrow_style.tail
                                == crate::features::arrow::ArrowTail::Pointed
                        }
                        ToggleField::ArrowRoundedTail => {
                            editor_state.tool_settings.arrow_style.tail
                                == crate::features::arrow::ArrowTail::Rounded
                        }
                        ToggleField::FixedRatio => editor_state.tool_settings.fixed_ratio,
                        ToggleField::Bold => editor_state.tool_settings.bold,
                        ToggleField::Italic => editor_state.tool_settings.italic,
                        ToggleField::Outline => editor_state.tool_settings.outline,
                        ToggleField::Fill => editor_state.tool_settings.fill,
                    },
                };
                editor_state.settings_panel.set_toggled(idx, value);
            }
            _ => {}
        }
    }

    if source_changed
        && editor_state.color_popover.open
        && ((editor_state.color_popover.target == ColorTarget::Outline
            && !editor_state.settings_panel.has_outline_swatch())
            || (editor_state.color_popover.target == ColorTarget::TextBackground
                && !new_widgets
                    .iter()
                    .any(|widget| widget.color_target() == Some(ColorTarget::TextBackground))))
    {
        close_color_popover(editor_state, dirty_mask);
    }

    let arranged = editor_state.settings_panel.arrange(available_width);
    let should_be_visible = !new_widgets.is_empty() && !editor_state.tool_active && !editor_state.ui_hidden;

    if should_be_visible {
        let monitor = editor_state.toolbar.monitor_idx;
        let bounds = editor_state.placements[monitor].size;
        let locked_under_pointer = old_rect
            .filter(|_| old_monitor == monitor && editor_state.settings_panel.visible)
            .filter(|old| {
                let interacting = editor_state.input.text_property_press.is_some()
                    || editor_state.settings_panel.is_editing()
                    || editor_state.settings_panel.arrow_held.is_some()
                    || editor_state.color_popover.open
                    || editor_state.font_panel.open
                    || editor_state.arrow_popover.open
                    || editor_state.line_popover.open
                    || editor_state.filter_popover.open
                    || (editor_state.input.pointer.monitor_idx == monitor
                        && crate::ui::selection_size::state::contains(
                            *old,
                            editor_state.input.pointer.local,
                        ));
                let anchored_to_toolbar = editor_state
                    .toolbar
                    .rect()
                    .filter(|_| editor_state.toolbar.monitor_idx == monitor)
                    .is_none_or(|tb| {
                        old.intersect(&tb).is_none()
                            && old
                                .outset(16.0, 16.0)
                                .is_some_and(|near| near.intersect(&tb).is_some())
                    });
                interacting && anchored_to_toolbar
            })
            .map(|old| {
                let (w, h) = editor_state.settings_panel.size;
                (
                    old.left().clamp(8.0, (bounds.0 as f32 - w - 8.0).max(8.0)),
                    old.top().clamp(8.0, (bounds.1 as f32 - h - 8.0).max(8.0)),
                )
            });
        let (pos, monitor_idx) = locked_under_pointer
            .map(|pos| (pos, monitor))
            .unwrap_or_else(|| compute_settings_placement(editor_state));
        editor_state.settings_panel.position = pos;
        editor_state.settings_panel.render_pos = pos;
        editor_state.settings_panel.monitor_idx = monitor_idx;
        editor_state.settings_panel.visible = true;
    } else {
        editor_state.settings_panel.visible = false;
        editor_state.settings_panel.arrow_held = None;
    }

    sync_panel_rect(
        &mut editor_state.settings_panel,
        old_rect,
        old_monitor,
        source_changed || layout_changed || arranged,
        &mut editor_state.damage_rects,
        dirty_mask,
    );

    if editor_state.settings_panel.rect().is_some() {
        let prev_hover = editor_state.settings_panel.hovered;
        let (_, hovered) = editor_state
            .settings_panel
            .hit_test(editor_state.input.pointer.local);
        let hovered_arrow = hovered.and_then(|idx| {
            editor_state
                .settings_panel
                .stepper_arrow_hit(idx, editor_state.input.pointer.local)
                .map(|arrow| (idx, arrow))
        });

        if hovered != prev_hover
            && !editor_state.settings_panel.is_editing()
            && editor_state.input.text_property_press.is_none()
        {
            let snapshot = editor_state.settings_panel.pre_edit_snapshot.take();
            editor_state.commit_snapshot(snapshot);
        }

        sync_panel_hover(
            &mut editor_state.settings_panel,
            (hovered, hovered_arrow),
            &mut editor_state.damage_rects,
            dirty_mask,
        );

        if let Some(hold) = editor_state.settings_panel.arrow_held.as_ref() {
            let still_on_arrow = hovered_arrow == Some((hold.widget_idx, hold.arrow));
            if !still_on_arrow {
                editor_state.settings_panel.arrow_held = None;
            }
        }
    } else if !editor_state.settings_panel.is_editing() {
        let snapshot = editor_state.settings_panel.pre_edit_snapshot.take();
        editor_state.commit_snapshot(snapshot);
    }
}

/// 【属性面板】【弹层位置】根据 editor_state 与 width、height、offset 评估属性栏四侧并避开选区、标注与工具栏；返回显示器本地坐标和显示器索引
pub fn compute_popover_placement(
    editor_state: &EditorState,
    (width, height): (f32, f32),
    offset: f32,
) -> ((f32, f32), usize) {
    use super::avoidance::{self, CollectOptions, Weights};
    let sp = &editor_state.settings_panel;
    let monitor_idx = sp.monitor_idx;
    let bounds = editor_state.placements[monitor_idx].size;
    let screen = tiny_skia::Rect::from_xywh(0.0, 0.0, bounds.0 as f32, bounds.1 as f32).unwrap();
    let anchor = sp.rect().unwrap_or_else(|| {
        tiny_skia::Rect::from_xywh(
            sp.render_pos.0,
            sp.render_pos.1,
            sp.size.0.max(1.0),
            sp.size.1.max(1.0),
        )
        .unwrap()
    });
    let scene = avoidance::collect(
        editor_state,
        monitor_idx,
        CollectOptions {
            exclude_toolbar: false,
            exclude_action_toolbar: false,
            exclude_settings: false,
            exclude_selection_size: true,
            exclude_popovers: true,
            exclude_translation: true,
            include_pointer: false,
            pointer_radius: 0.0,
        },
    );
    let candidates = avoidance::anchored_sides(
        anchor,
        anchor.left(),
        (width, height),
        offset,
        screen,
        offset.max(8.0),
        scene.selection,
        true,
    );
    let chosen = avoidance::best_candidate(candidates, &scene, Weights::default());
    let position = chosen.map_or((offset, offset), |rect| (rect.left(), rect.top()));
    (position, monitor_idx)
}
