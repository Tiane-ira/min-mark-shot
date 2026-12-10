//! 【编辑启动】【工具选择】保留原版普通、全屏和文件工具的逐级覆盖关系

use super::Launch;
use crate::tools::Tool;

/// 【编辑启动】【初始工具】按 launch 返回全屏编辑工具；显式配置优先，截图默认选择范围
pub(super) fn initial(launch: &Launch) -> Tool {
    launch
        .fullscreen_default_tool
        .or(launch.default_tool)
        .unwrap_or(Tool::Selection)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 【编辑启动回归】【工具优先级】全屏工具优先于普通默认工具，无参数、无返回值
    #[test]
    fn fullscreen_tool_inherits_normal_default() {
        let mut launch = Launch {
            default_tool: Some(Tool::Pen),
            fullscreen_default_tool: Some(Tool::Arrow),
            fullscreen: true,
            ..Launch::default()
        };
        assert_eq!(initial(&launch), Tool::Arrow);
        launch.fullscreen_default_tool = None;
        assert_eq!(initial(&launch), Tool::Pen);
        launch.default_tool = None;
        assert_eq!(initial(&launch), Tool::Selection);
    }
}
