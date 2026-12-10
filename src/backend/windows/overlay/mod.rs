//! 【Windows覆盖层】【资源状态】原生窗口固定在创建线程，冻结来源由共享业务拥有

mod events;
mod presentation;

use super::{input::Decoder, native};
use crate::{
    backend::task_wake,
    theme::config_watch,
    types::{DamageRect, Output, OverlayEvent},
};
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

pub struct Overlay {
    outputs: Vec<Output>,
    surfaces: Vec<(usize, native::Window)>,
    queue: native::EventQueue,
    wake: task_wake::Source,
    theme: Option<config_watch::Watch>,
    pending: VecDeque<OverlayEvent>,
    decoder: Decoder,
    cursor_output: Option<usize>,
    last_cursor: Option<crate::types::CursorIcon>,
    composited: bool,
    staged: Vec<Option<Option<DamageRect>>>,
    last_present: Vec<Option<Instant>>,
    frame_interval: Vec<Duration>,
    text: Option<crate::types::text_input::Snapshot>,
    focus: Option<crate::types::text_input::Focus>,
    popup: Option<(u64, usize, native::Window)>,
    window_focused: bool,
    focus_retried: bool,
}

impl Overlay {
    /// 【Windows覆盖层】【未映射构造】无参数，发现显示器并创建等待来源，返回不包含屏幕缓冲或映射表面的覆盖层
    pub fn new() -> crate::AppResult<Self> {
        Ok(Self {
            outputs: native::monitors()?.into_iter().map(Output::new).collect(),
            surfaces: Vec::new(),
            queue: Default::default(),
            wake: task_wake::Source::new()?,
            theme: config_watch::Watch::current(),
            pending: VecDeque::new(),
            decoder: Default::default(),
            cursor_output: None,
            last_cursor: None,
            composited: true,
            staged: Vec::new(),
            last_present: Vec::new(),
            frame_interval: Vec::new(),
            popup: None,
            text: None,
            focus: None,
            window_focused: false,
            focus_retried: false,
        })
    }

    /// 【Windows覆盖层】【表面查询】按index返回当前选定输出窗口，超界返回明确错误，不回退到其他显示器
    fn surface(&mut self, index: usize) -> crate::AppResult<&mut native::Window> {
        self.surfaces
            .get_mut(index)
            .map(|entry| &mut entry.1)
            .ok_or_else(|| "Windows output surface is unavailable".into())
    }

    /// 【Windows覆盖层】【脏区累积】合并同帧多次提交的脏矩形，None 升级为整屏刷新
    fn stage_damage(&mut self, index: usize, damage: Option<DamageRect>) {
        if let Some(slot) = self.staged.get_mut(index) {
            *slot = merge_staged_damage(*slot, damage);
        }
    }
}

pub(crate) fn union_damage(a: DamageRect, b: DamageRect) -> DamageRect {
    let left = a.0.min(b.0);
    let top = a.1.min(b.1);
    let right = a.0.saturating_add(a.2).max(b.0.saturating_add(b.2));
    let bottom = a.1.saturating_add(a.3).max(b.1.saturating_add(b.3));
    (left, top, right - left, bottom - top)
}

pub(crate) fn merge_staged_damage(
    current: Option<Option<DamageRect>>,
    incoming: Option<DamageRect>,
) -> Option<Option<DamageRect>> {
    match (current, incoming) {
        (None, damage) => Some(damage),
        (Some(None), _) | (Some(Some(_)), None) => Some(None),
        (Some(Some(a)), Some(b)) => Some(Some(union_damage(a, b))),
    }
}
