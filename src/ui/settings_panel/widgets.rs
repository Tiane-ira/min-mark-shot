//! 【属性面板】【控件组合】定义值、动作和各工具的属性控件

use crate::tools::Tool;
use crate::types::annotations::{Annotation, AnnotationShape};
use crate::ui::color_popover::ColorTarget;
use crate::ui::panel::PanelItem;
use std::time::Instant;

#[derive(Debug, Clone, Copy)]
pub enum ToggleVisual {
    Checkbox { label: &'static str },
}

/// 【属性面板】【动作类型】只触发操作，不保存开关或数值状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsAction {
    ArrowStyles,
    LineStyles,
    FilterModes,
}

impl SettingsAction {
    /// 【属性面板】【动作图标】返回当前动作使用的逻辑图标尺寸
    pub fn icon_size(self) -> f32 {
        crate::config::get().settings_panel.icon_size
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepperRange {
    Stroke,
    Font,
    Strength,
    LineWidth,
    CornerRadius,
}

impl StepperRange {
    /// 【属性面板】【数值范围】返回当前数值类型的最小值、最大值与步长
    pub fn get(self) -> (f32, f32, f32) {
        let tools = &crate::config::get().tools;
        match self {
            StepperRange::CornerRadius => (0.0, 256.0, 1.0),
            StepperRange::Stroke => (tools.stroke.min, tools.stroke.max, tools.stroke.step),
            StepperRange::Font => (tools.font.min, tools.font.max, tools.font.step),
            StepperRange::Strength => {
                let (min, max) = crate::types::tool_settings::STRENGTH;
                (min, max, tools.redact.step)
            }
            StepperRange::LineWidth => {
                let (min, max) = crate::features::line::WIDTH;
                (min, max, 1.0)
            }
        }
    }
}

#[derive(Debug, Clone)]
pub enum SettingsWidget {
    TextControl(crate::ui::text_properties::layout::Control),
    ColorSwatch(ColorTarget),
    Action {
        action: SettingsAction,
        svg: &'static str,
    },
    Stepper {
        label: &'static str,
        range: StepperRange,
        unit: &'static str,
    },
    Toggle {
        visual: ToggleVisual,
        field: ToggleField,
    },
    Separator,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepperArrow {
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArrowHoldState {
    pub widget_idx: usize,
    pub arrow: StepperArrow,
    pub started_at: Instant,
    pub last_step_at: Instant,
    pub repeat_count: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSource {
    Tool(Tool),
    Annotation(u64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToggleField {
    Bold,
    Italic,
    Outline,
    Fill,
    FixedRatio,
    ArrowBidirectional,
    ArrowPointedTail,
    ArrowRoundedTail,
}

impl ToggleField {
    /// 【属性面板】【样式图标】返回当前开关使用的逻辑图标尺寸
    pub fn icon_size(self) -> f32 {
        crate::config::get().settings_panel.icon_size
    }
}

/// 【属性面板】【工具控件】依据 tool 返回颜色、尺寸和样式等属性控件
pub fn widgets_for_tool(tool: Tool) -> &'static [SettingsWidget] {
    match tool {
        Tool::Arrow => &[
            SettingsWidget::ColorSwatch(ColorTarget::Main),
            SettingsWidget::Action {
                action: SettingsAction::ArrowStyles,
                svg: crate::ui::icons::ARROW,
            },
            SettingsWidget::Action {
                action: SettingsAction::LineStyles,
                svg: crate::ui::icons::ARROW,
            },
            SettingsWidget::Toggle {
                visual: ToggleVisual::Checkbox {
                    label: "Double arrow",
                },
                field: ToggleField::ArrowBidirectional,
            },
            SettingsWidget::Toggle {
                visual: ToggleVisual::Checkbox {
                    label: "Pointed tail",
                },
                field: ToggleField::ArrowPointedTail,
            },
            SettingsWidget::Toggle {
                visual: ToggleVisual::Checkbox {
                    label: "Rounded tail",
                },
                field: ToggleField::ArrowRoundedTail,
            },
            SettingsWidget::Separator,
            SettingsWidget::Stepper {
                label: "",
                range: StepperRange::LineWidth,
                unit: "px",
            },
        ],
        Tool::Pen => &[
            SettingsWidget::ColorSwatch(ColorTarget::Main),
            SettingsWidget::Separator,
            SettingsWidget::Stepper {
                label: "",
                range: StepperRange::Stroke,
                unit: "px",
            },
        ],
        Tool::Text => TEXT_WIDGETS,
        Tool::Rectangle => &[
            SettingsWidget::ColorSwatch(ColorTarget::Main),
            SettingsWidget::Separator,
            SettingsWidget::Stepper {
                label: "",
                range: StepperRange::Stroke,
                unit: "px",
            },
            SettingsWidget::Separator,
            SettingsWidget::Toggle {
                visual: ToggleVisual::Checkbox { label: "Fill" },
                field: ToggleField::Fill,
            },
            FIXED_RATIO,
            CORNER_RADIUS,
        ],
        Tool::Redact => &[
            SettingsWidget::ColorSwatch(ColorTarget::Main),
            SettingsWidget::Action {
                action: SettingsAction::FilterModes,
                svg: crate::ui::icons::REDACT,
            },
            SettingsWidget::Separator,
            SettingsWidget::Stepper {
                label: "",
                range: StepperRange::Strength,
                unit: "",
            },
            SettingsWidget::Separator,
            CORNER_RADIUS,
        ],
        _ => &[],
    }
}

const CORNER_RADIUS: SettingsWidget = SettingsWidget::Stepper {
    label: "R",
    range: StepperRange::CornerRadius,
    unit: "px",
};
const FIXED_RATIO: SettingsWidget = SettingsWidget::Toggle {
    visual: ToggleVisual::Checkbox { label: "1:1" },
    field: ToggleField::FixedRatio,
};

pub const TEXT_WIDGETS: &[SettingsWidget] = &[
    SettingsWidget::TextControl(crate::ui::text_properties::layout::Control::Size),
    SettingsWidget::TextControl(crate::ui::text_properties::layout::Control::Opacity),
    SettingsWidget::TextControl(crate::ui::text_properties::layout::Control::Color),
    SettingsWidget::TextControl(crate::ui::text_properties::layout::Control::Background),
    SettingsWidget::TextControl(crate::ui::text_properties::layout::Control::Font),
];
pub const TEXT_EDIT_WIDGETS: &[SettingsWidget] = &[
    SettingsWidget::TextControl(crate::ui::text_properties::layout::Control::Size),
    SettingsWidget::TextControl(crate::ui::text_properties::layout::Control::Opacity),
    SettingsWidget::TextControl(crate::ui::text_properties::layout::Control::Color),
    SettingsWidget::TextControl(crate::ui::text_properties::layout::Control::Background),
    SettingsWidget::TextControl(crate::ui::text_properties::layout::Control::Font),
    SettingsWidget::TextControl(crate::ui::text_properties::layout::Control::Edit),
];

impl SettingsWidget {
    /// 【属性面板】【颜色目标】返回普通或文字控件对应的取色目标，非颜色按钮返回空值
    pub fn color_target(&self) -> Option<ColorTarget> {
        use crate::ui::text_properties::layout::Control;
        match self {
            Self::ColorSwatch(target) => Some(*target),
            Self::TextControl(Control::Color) => Some(ColorTarget::Main),
            Self::TextControl(Control::Background) => Some(ColorTarget::TextBackground),
            _ => None,
        }
    }
}

/// 【属性面板】【标注控件】依据 ann 的形状返回可编辑属性控件
pub fn widgets_for_annotation(ann: &Annotation) -> &'static [SettingsWidget] {
    match &ann.shape {
        AnnotationShape::Arrow { .. } => widgets_for_tool(Tool::Arrow),
        AnnotationShape::Text { .. } => widgets_for_tool(Tool::Text),
        AnnotationShape::Redact { .. } => widgets_for_tool(Tool::Redact),
        AnnotationShape::Rectangle { .. } => widgets_for_tool(Tool::Rectangle),
        AnnotationShape::Pen { .. } => widgets_for_tool(Tool::Pen),
    }
}

impl PanelItem for SettingsWidget {
    /// 【属性面板】【控件尺寸】返回当前控件的逻辑宽度
    fn size(&self) -> f32 {
        let cfg = &crate::config::get().settings_panel;
        let width = match self {
            SettingsWidget::TextControl(_) => cfg.icon_button_size,
            SettingsWidget::ColorSwatch(_) => cfg.swatch_size,
            SettingsWidget::Action {
                action:
                    SettingsAction::ArrowStyles
                    | SettingsAction::LineStyles
                    | SettingsAction::FilterModes,
            ..
            } => cfg.icon_button_size + 16.0,
            SettingsWidget::Stepper { .. } => cfg.stepper_width,
            SettingsWidget::Toggle { visual, .. } => match visual {
                ToggleVisual::Checkbox { label } => {
                    let chars = if crate::ui::language::Language::current()
                        == crate::ui::language::Language::Chinese
                        && *label == "Fill"
                    {
                        4.0
                    } else {
                        let label = super::draw_controls::localized_toggle_label(label);
                        let scale = if crate::ui::language::Language::current()
                            == crate::ui::language::Language::Chinese
                        {
                            2.0
                        } else {
                            1.0
                        };
                        label.chars().count() as f32 * scale
                    };
                    (24.0 + chars * cfg.char_width).max(48.0)
                }
            },
            SettingsWidget::Separator => cfg.separator_slot,
        };
        width * crate::ui::toolbar::metrics::properties_scale()
    }

    /// 【属性面板】【控件间距】返回当前控件之后的逻辑留白
    fn trailing_padding(&self) -> f32 {
        match self {
            SettingsWidget::Separator => 0.0,
            _ => crate::config::get().settings_panel.item_gap,
        }
    }

    /// 【属性面板】【控件命中】返回当前控件是否接受按钮交互
    fn is_button(&self) -> bool {
        matches!(
            self,
            SettingsWidget::TextControl(_)
                | SettingsWidget::ColorSwatch(_)
                | SettingsWidget::Action { .. }
                | SettingsWidget::Stepper { .. }
                | SettingsWidget::Toggle { .. }
        )
    }
}
