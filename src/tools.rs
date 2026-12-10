pub(crate) mod drawing_space;
pub mod filter;
pub mod line;
pub(crate) mod names;
pub mod pen;
pub mod pick;
pub mod selection;
mod selection_constraints;
pub mod simple_shapes;
pub mod text;

use crate::editor::EditorState;
use crate::tools::filter::FilterTool;
use crate::tools::pen::PenTool;
use crate::tools::pick::PickTool;
use crate::tools::selection::SelectionTool;
use crate::tools::simple_shapes::SimpleShapeTool;
use crate::tools::text::TextTool;
use crate::types::annotations::AnnotationShape;
use crate::types::{CursorIcon, MouseButton, SpecialKey, StrokeGroup, ToolSettings};
// ==========================================
// 1. Available Tools
// ==========================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, strum::EnumIter)]
pub enum Tool {
    Selection,
    Rectangle,
    Arrow,
    Pen,
    Text,
    Pick,
    Redact,
}

impl Tool {
    /// 【标注】【绘图类型】返回工具是否拥有可取消的未提交图形；不包含已有标注的拖动或文字编辑
    pub fn is_drawing(self) -> bool {
        matches!(
            self,
            Self::Rectangle | Self::Arrow | Self::Pen | Self::Redact
        )
    }
}

// ==========================================
// 2. trait
// ==========================================
pub trait ToolBehavior {
    fn on_button(
        &self,
        state: &mut EditorState,
        button: MouseButton,
        pressed: bool,
        dirty_mask: &mut u32,
    );
    fn on_move(&self, state: &mut EditorState, global: (f64, f64), dirty_mask: &mut u32);
    fn on_activate(&self, _state: &mut EditorState, _dirty_mask: &mut u32) {}
    fn on_deactivate(&self, _state: &mut EditorState, _dirty_mask: &mut u32) {}
    fn on_text(&self, _state: &mut EditorState, _ch: char, _dirty_mask: &mut u32) {}
    fn on_key(&self, _state: &mut EditorState, _key: SpecialKey, _dirty_mask: &mut u32) {}
    // default cursor shape is crosshair
    fn cursor(&self, _state: &EditorState) -> CursorIcon {
        CursorIcon::Crosshair
    }
}

// ==========================================
// 3. Static dispatching
// ==========================================
fn simple_shape(tool: Tool, settings: &ToolSettings) -> SimpleShapeTool {
    SimpleShapeTool {
        make_shape: match tool {
            Tool::Rectangle => |start, end, ts| AnnotationShape::Rectangle {
                start,
                end,
                filled: ts.fill,
                radius: ts.rectangle_radius,
                fixed_ratio: ts.fixed_ratio,
            },
            _ => unreachable!("simple shapes only include rectangles"),
        },
        settings: settings.clone(),
        stroke_width: settings.stroke(StrokeGroup::of_tool(tool)),
        snap: false,
    }
}

pub fn dispatch_move(
    tool: Tool,
    state: &mut EditorState,
    global: (f64, f64),
    dirty_mask: &mut u32,
) {
    match tool {
        Tool::Selection => SelectionTool.on_move(state, global, dirty_mask),
        Tool::Pick => PickTool.on_move(state, global, dirty_mask),
        Tool::Text => TextTool.on_move(state, global, dirty_mask),
        Tool::Pen => PenTool.on_move(state, global, dirty_mask),
        Tool::Redact => FilterTool.on_move(state, global, dirty_mask),
        Tool::Arrow => line::LineTool { arrow: true }.on_move(state, global, dirty_mask),
        Tool::Rectangle => {
            simple_shape(tool, &state.tool_settings).on_move(state, global, dirty_mask);
        }
    }
}

pub fn dispatch_button(
    tool: Tool,
    state: &mut EditorState,
    button: MouseButton,
    pressed: bool,
    dirty_mask: &mut u32,
) {
    match tool {
        Tool::Selection => SelectionTool.on_button(state, button, pressed, dirty_mask),
        Tool::Pick => PickTool.on_button(state, button, pressed, dirty_mask),
        Tool::Text => TextTool.on_button(state, button, pressed, dirty_mask),
        Tool::Pen => PenTool.on_button(state, button, pressed, dirty_mask),
        Tool::Redact => FilterTool.on_button(state, button, pressed, dirty_mask),
        Tool::Arrow => line::LineTool { arrow: true }.on_button(state, button, pressed, dirty_mask),
        Tool::Rectangle => {
            simple_shape(tool, &state.tool_settings).on_button(state, button, pressed, dirty_mask);
        }
    }
}

pub fn dispatch_activate(_tool: Tool, _state: &mut EditorState, _dirty_mask: &mut u32) {}

pub fn dispatch_deactivate(tool: Tool, state: &mut EditorState, dirty_mask: &mut u32) {
    match tool {
        Tool::Pick => PickTool.on_deactivate(state, dirty_mask),
        Tool::Text => TextTool.on_deactivate(state, dirty_mask),
        Tool::Redact => FilterTool.on_deactivate(state, dirty_mask),
        Tool::Rectangle | Tool::Arrow | Tool::Pen => {
            crate::editor::drawing_gesture::cancel(state, dirty_mask)
        }
        Tool::Selection => {}
    }
}

pub fn dispatch_text(tool: Tool, state: &mut EditorState, ch: char, dirty_mask: &mut u32) {
    if tool == Tool::Text {
        TextTool.on_text(state, ch, dirty_mask)
    }
}

pub fn dispatch_key(tool: Tool, state: &mut EditorState, key: SpecialKey, dirty_mask: &mut u32) {
    if tool == Tool::Text {
        TextTool.on_key(state, key, dirty_mask);
    } else if tool == Tool::Pick {
        PickTool.on_key(state, key, dirty_mask);
    }
}

pub fn dispatch_cursor(tool: Tool, state: &EditorState) -> CursorIcon {
    match tool {
        Tool::Selection => SelectionTool.cursor(state),
        Tool::Pick => PickTool.cursor(state),
        Tool::Text => TextTool.cursor(state),
        Tool::Pen | Tool::Rectangle | Tool::Arrow | Tool::Redact => CursorIcon::Crosshair,
    }
}
