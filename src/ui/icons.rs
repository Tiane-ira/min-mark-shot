use crate::tools::Tool;
use crate::types::Finish;

pub const APPLICATION: &str = include_str!("../../assets/hicolor/scalable/apps/mini-shot.svg");

pub const SELECTION: &str = include_str!("../../assets/icons/mini-shot/tool-move.svg");
pub const ARROW: &str = include_str!("../../assets/icons/mini-shot/tool-arrow.svg");
pub const RECTANGLE: &str = include_str!("../../assets/icons/mini-shot/tool-rectangle.svg");
pub const TEXT: &str = include_str!("../../assets/icons/mini-shot/tool-text.svg");
pub const PEN: &str = include_str!("../../assets/icons/mini-shot/tool-pen.svg");
pub const PICK: &str = include_str!("../../assets/icons/mini-shot/tool-select.svg");
pub const REDACT: &str = include_str!("../../assets/icons/mini-shot/tool-mosaic.svg");
pub const BLURRED: &str = include_str!("../../assets/icons/blur.svg");
pub const PIXELATED: &str = include_str!("../../assets/icons/pixelate.svg");
pub const ITALIC: &str = include_str!("../../assets/icons/italic.svg");
pub const BOLD: &str = include_str!("../../assets/icons/bold.svg");
pub const COPY: &str = include_str!("../../assets/icons/mini-shot/copy.svg");
pub const CLOSE: &str = include_str!("../../assets/icons/mini-shot/cancel.svg");
pub const CHEVRON_DOWN: &str = include_str!("../../assets/icons/mini-shot/chevron-down.svg");
pub const TRASH: &str = include_str!("../../assets/icons/trash.svg");
pub const CHECK: &str = include_str!("../../assets/icons/check.svg");
pub const MINI_SHOT_CHECK: &str = include_str!("../../assets/icons/mini-shot/check.svg");
pub const PIN: &str = include_str!("../../assets/icons/mini-shot/pin.svg");
pub const SAVE: &str = include_str!("../../assets/icons/mini-shot/save.svg");

/// used in the toolbar
pub fn get_svg_for_tool(tool: Tool) -> (&'static str, f32) {
    let size = &crate::config::get().toolbar.icons;
    match tool {
        Tool::Selection => (SELECTION, size.selection),
        Tool::Pick => (PICK, size.pick),
        Tool::Text => (TEXT, size.text),
        Tool::Pen => (PEN, size.pen),
        Tool::Arrow => (ARROW, size.arrow),
        Tool::Rectangle => (RECTANGLE, size.rectangle),
        Tool::Redact => (REDACT, size.redact),
    }
}

pub fn get_svg_for_finish(finish: Finish) -> (&'static str, f32) {
    let size = &crate::config::get().toolbar.icons;
    match finish {
        Finish::Pin => (PIN, size.pin),
        Finish::Copy => (COPY, size.copy),
        Finish::Save => (SAVE, size.save),
    }
}

/// icons besides tools
pub const EXTRA_ICONS: &[&str] = &[
    crate::ui::text_properties::icons::SIZE,
    crate::ui::text_properties::icons::OPACITY,
    crate::ui::text_properties::icons::COLOR,
    crate::ui::text_properties::icons::BACKGROUND,
    crate::ui::text_properties::icons::FONT,
    crate::ui::text_properties::icons::EDIT,
    ITALIC,
    BOLD,
    BLURRED,
    PIXELATED,
    COPY,
    CLOSE,
    CHEVRON_DOWN,
    TRASH,
    CHECK,
    MINI_SHOT_CHECK,
    PIN,
    SAVE,
];

#[cfg(test)]
mod tests {
    use super::*;
    use strum::IntoEnumIterator;

    /// `load_icons_cache` parses every icon with `expect`, so inccorrent one is
    /// a panic on launch rather than a missing glyph. Catch it here instead.
    #[test]
    fn every_icon_parses() {
        let opt = usvg::Options::default();
        let all = Tool::iter()
            .map(|tool| get_svg_for_tool(tool).0)
            .chain(EXTRA_ICONS.iter().copied());
        for svg in all {
            usvg::Tree::from_str(svg, &opt).expect("embedded icon must parse");
        }
    }
}
