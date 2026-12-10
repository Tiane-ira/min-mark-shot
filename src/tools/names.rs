//! 【标注工具】【名称解析】命令行与配置使用相同的原版工具名称及别名

use super::Tool;

/// 【标注工具】【原版名称】将 value 的工具名称或别名转换为原生工具，返回未知名称错误
pub(crate) fn parse(value: &str) -> Result<Tool, String> {
    match value.to_ascii_lowercase().as_str() {
        "move" | "selection" => Ok(Tool::Selection),
        "select" | "pick" => Ok(Tool::Pick),
        "pen" => Ok(Tool::Pen),
        "arrow" => Ok(Tool::Arrow),
        "rectangle" | "rect" => Ok(Tool::Rectangle),
        "text" => Ok(Tool::Text),
        "mosaic" | "redact" => Ok(Tool::Redact),
        _ => Err(format!("unknown annotation tool: {value}")),
    }
}
