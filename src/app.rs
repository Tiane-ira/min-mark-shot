pub(crate) mod annotation_selection;
mod capture_setup;
mod capture_visibility;
mod cursor_magnifier;
use capture_setup::start_capture;
mod event_loop;
pub(crate) mod selection_size;
mod theme_switch;
use event_loop::run_overlay;
mod foreground_residency;
mod frame_backdrop;
#[cfg(all(test, target_os = "linux"))]
mod frame_lifecycle_overlay;
#[cfg(all(test, target_os = "linux"))]
mod frame_lifecycle_tests;
mod frame_render;
use frame_render::Pacing;
use frame_render::{clear_frame_state, render_dirty_monitors};
mod export;
pub(crate) use export::render_final;
pub use export::selection_render_info;

mod actions;
mod delay;
mod finish;
mod init;
pub(crate) mod input;
mod instant;
mod layers;
pub(crate) mod panels;

mod pointer_history;
#[cfg(test)]
pub(crate) mod region_rendering_test_support;
mod save_as;
mod startup_tool;
pub(crate) mod text_caret;
pub(crate) mod text_context_menu;
pub(crate) mod text_input;
mod text_menu_surface;

pub(crate) use init::{build_captures, build_placements, load_icons_cache};
pub(crate) use input::select_tool;
pub(crate) use input::text_reedit;

use crate::backend::ScreenOverlay;
use crate::backend::{FRAME_FALLBACK, initialize_overlay};
use crate::editor::dirty::{apply_damage_rects, is_dirty, mark_all_dirty};
use crate::editor::{EditorState, Layers, TextState};
use crate::profiler::Profiler;
use crate::renderer;
use crate::theme::anim;
use crate::tools::Tool;
use crate::tools::selection::{global_selection_to_local, selection_edges_for_monitor};
use crate::types::{DamageRect, Mode, Outputs, OverlayEvent, Placement, SelectionEdges};
use crate::ui::panel::UiPanel;
use crate::ui::panel::{AnimatedPanel, panel_to_draw, tick_panel_animation};
use crate::utils::{encode_png, get_full_workspace_rect};

use cosmic_text::SwashCache;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tiny_skia::Rect;

const POINTER_GRACE: Duration = Duration::from_millis(100);

// ************************* //
//      ENTRY POINT          //
// ************************* //

/// Launch options from the command line.
#[derive(Debug, Clone, Default)]
pub struct Launch {
    pub mode: Mode,
    pub one_monitor: bool,
    pub all_outputs: bool,
    pub to: Option<Outputs>,
    pub output: Option<PathBuf>,
    pub speed: bool,
    pub shot_at: Option<Instant>,
    pub fullscreen: bool,
    pub display_names: Vec<String>,
    pub include_cursor: bool,
    pub default_tool: Option<Tool>,
    pub fullscreen_default_tool: Option<Tool>,
    pub default_color: Option<crate::theme::Rgba>,
}

impl Launch {
    /// 【截图】【任务检查】交互编辑始终具有工作；快捷模式必须具有导出输出
    fn has_work(&self) -> bool {
        self.mode == Mode::Editor || !self.outputs().is_empty()
    }

    fn outputs(&self) -> Outputs {
        let mut outputs = self.to.unwrap_or(crate::config::get().general.to);
        outputs.save |= self.output.is_some();
        outputs.primary = false;
        outputs
    }

    fn warn_ignored(&self) {
        let to = self.to.unwrap_or_default();
        if to.primary {
            log::info!("r (primary selection) is not supported, ignoring it");
        }
    }
}

pub async fn run(
    conn: crate::backend::session::Session,
    launch: Launch,
) -> Result<(), Box<dyn std::error::Error>> {
    launch.warn_ignored();
    if !launch.has_work() {
        return Err("nothing to do with the shot: pass --to or set general.to".into());
    }
    match launch.mode {
        Mode::Editor | Mode::Region => make_screenshot(conn, launch).await,
        Mode::Full => instant::full(conn, launch).await,
        Mode::Window => instant::window(conn, launch).await,
    }
}

/// 【截图会话】【完整编辑】按 conn 与 launch 运行桌面截图和编辑，返回完成状态或具体错误
async fn make_screenshot(
    conn: crate::backend::session::Session,
    mut launch: Launch,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut prof = Profiler::new(launch.speed);

    let (mut editor_state, mut overlay) = start_capture(conn, &mut launch, &mut prof).await?;
    editor_state.to = launch.outputs();
    editor_state.toolbar.to = editor_state.to;
    editor_state.output = launch.output.clone();
    editor_state.mode = launch.mode;
    editor_state.after_selection_tool = launch.default_tool.unwrap_or(Tool::Selection);
    if let Some(color) = launch.default_color {
        editor_state.tool_settings.color = color.color();
    }
    editor_state.fullscreen_scope = launch.fullscreen;
    if launch.fullscreen {
        if editor_state.selection.zone.is_none() {
            editor_state.selection.zone = get_full_workspace_rect(&editor_state.placements);
        }
        let initial_tool = startup_tool::initial(&launch);
        select_tool(&mut editor_state, initial_tool, &mut 0);
    }
    if editor_state.region() {
        editor_state.ui_hidden = true;
        editor_state.toolbar.start_hidden();
    }

    input::refresh_panels(&mut editor_state, &mut 0);
    init::initial_paint(&mut editor_state, &mut overlay, &mut prof)?;
    if let Some(controller) = crate::features::single_instance::context::current() {
        controller.active();
    }
    prof.dump();

    let _exit = run_overlay(&mut editor_state, &mut overlay)?;
    let open_settings = editor_state.open_settings;
    // (saving what user chose)
    crate::editor::saved::save(
        &editor_state.tool_settings,
        &editor_state.color_popover.history,
        &editor_state.color_popover.initial_history,
        !editor_state.magnifier.hidden,
    );

    let result = finish::finish_capture(&mut editor_state).await;
    overlay.finish_clipboard()?;
    if open_settings && let Err(error) = crate::utils::spawn_self(&["--settings"], &[]) {
        log::error!("【截图】【打开设置】{error}");
    }
    result
}

#[cfg(test)]
mod launch_tests {
    use super::*;

    /// 【启动测试】【空输出检查】验证交互模式允许空输出，快捷图片捕获仍要求导出目标
    #[test]
    fn only_interactive_modes_accept_empty_outputs() {
        for mode in [Mode::Editor, Mode::Region, Mode::Full, Mode::Window] {
            let launch = Launch {
                mode,
                to: Some(Outputs::default()),
                ..Launch::default()
            };
            assert_eq!(launch.has_work(), mode == Mode::Editor);
        }
    }
}
