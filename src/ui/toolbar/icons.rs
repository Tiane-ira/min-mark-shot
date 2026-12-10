//! 【截图工具栏】【图标映射】主侧栏共用统一画布、线宽和视觉尺寸的 SVG

use super::ToolbarButton;
use crate::ui::icons;

pub const CLEAR: &str = include_str!("../../../assets/icons/mini-shot/clear.svg");
pub const UNDO: &str = include_str!("../../../assets/icons/mini-shot/undo.svg");
pub const REDO: &str = include_str!("../../../assets/icons/mini-shot/redo.svg");
pub const SCOPE: &str = include_str!("../../../assets/icons/mini-shot/capture-scope.svg");
pub const LAYOUT: &str = include_str!("../../../assets/icons/mini-shot/toolbar-layout.svg");
pub const SAVE_AS: &str = include_str!("../../../assets/icons/mini-shot/save-as.svg");
pub const SETTINGS: &str = include_str!("../../../assets/icons/mini-shot/settings.svg");
pub const EXTRA: &[&str] = &[CLEAR, UNDO, REDO, SCOPE, LAYOUT, SAVE_AS, SETTINGS];

/// 【截图工具栏】【图标查找】返回 button 的内置 SVG；工具大小由主副工具栏统一控制
pub fn icon(button: ToolbarButton) -> &'static str {
    match button {
        ToolbarButton::Tool(tool) => icons::get_svg_for_tool(tool).0,
        ToolbarButton::Finish(finish) => icons::get_svg_for_finish(finish).0,
        ToolbarButton::SaveAs => SAVE_AS,
        ToolbarButton::Undo => UNDO,
        ToolbarButton::Redo => REDO,
        ToolbarButton::Clear => CLEAR,
        ToolbarButton::Scope => SCOPE,
        ToolbarButton::Layout => LAYOUT,
        ToolbarButton::Settings => SETTINGS,
        ToolbarButton::Cancel => icons::CLOSE,
    }
}
