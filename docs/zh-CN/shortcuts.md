# 快捷键

[English](../shortcuts.md) | **简体中文**

本页列出截图界面内的默认按键。用于唤起截图的全局热键在 `[desktop]` 或**设置 → 常规**中配置。

## 完成动作与通用编辑

| 动作 | 默认按键 | 配置项 |
| --- | --- | --- |
| 确认并执行默认完成动作 | `Return` | `accept` |
| 复制到剪贴板 | `Ctrl+C` | `copy` |
| 保存 | `Ctrl+S` | `save` |
| 另存为 | `Ctrl+Alt+S` | `save_as` |
| 贴图 | `Ctrl+P` | `pin` |
| 打开设置窗口 | `Ctrl+,` | `settings` |
| 取消 | `Escape` | `cancel` |
| 撤销 | `Ctrl+Z` | `undo` |
| 重做 | `Ctrl+Shift+Z`、`Ctrl+Y` | `redo` |
| 全选标注 | `Ctrl+A` | `select_all` |
| 删除选中标注 | `Delete`、`Backspace` | `delete` |
| 显示或隐藏工具栏 | `Space` | `toggle_ui` |
| 开关指针放大镜 | `Shift+M` | `toggle_magnifier` |
| 切换浅色与深色主题 | `Ctrl+Shift+L` | `toggle_theme` |
| 增大粗细或字号 | `]` | `size_up` |
| 减小粗细或字号 | `[` | `size_down` |

下列动作默认无按键，可在 `[keys]` 中自行指定：
`clear_annotations`、`toggle_scope`、`toggle_toolbar_layout`。

## 标注工具切换

| 工具 | 默认按键 | 配置项 |
| --- | --- | --- |
| 选区 | `S` | `tool_selection` |
| 选择 | `V` | `tool_pick` |
| 文字 | `T` | `tool_text` |
| 画笔 | `P` | `tool_pen` |
| 箭头 | `A` | `tool_arrow` |
| 矩形 | `R` | `tool_rectangle` |
| 滤镜 | `M`、`X` | `tool_redact` |

## 选区微调

| 动作 | 默认按键 | 配置项 |
| --- | --- | --- |
| 移动 1 像素 | 方向键 | `move_left`、`move_right`、`move_up`、`move_down` |
| 移动 10 像素 | `Shift` + 方向键 | `move_*_fast` |
| 调整尺寸 1 像素 | `Alt` + 方向键 | `resize_left`、`resize_right`、`resize_up`、`resize_down` |
| 调整尺寸 10 像素 | `Alt+Shift` + 方向键 | `resize_*_fast` |

步长由 `[selection]` 的 `nudge`（默认 `1`）与 `nudge_fast`（默认 `10`）控制。

## 编辑修饰键

| 修饰键 | 效果 |
| --- | --- |
| `Shift` | 绘制正方形；箭头与旋转角度按 45 度吸附 |
| `Ctrl` | 缩放标注时保持长宽比 |
| 选区内双击 | 执行 `[capture] double_click_action`（默认 `copy`） |

## 修改快捷键

- **全局热键（设置界面）**：通过托盘右键菜单、工具栏设置按钮或 `mini-shot --settings` 打开设置窗口，在**常规**页面点击对应快捷键区域，直接按下目标组合键即可通过键位捕捉完成录入（按 `Esc` 取消本次捕捉，按 `Backspace`/`Delete` 清空热键）。
- **编辑器内快捷键（`config.toml`）**：编辑 `[keys]` 节点，值可为单个按键字符串、字符串数组或空数组 `[]`（表示取消绑定）：

```toml
[keys]
copy = "Ctrl+C"
redo = ["Ctrl+Shift+Z", "Ctrl+Y"]
clear_annotations = []
```
