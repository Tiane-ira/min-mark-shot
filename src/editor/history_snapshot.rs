//! 【编辑历史】【统一快照】把持久标注和选中状态作为同一次撤销状态保存

use crate::types::Annotation;

#[derive(Clone, Debug, PartialEq)]
pub struct HistorySnapshot {
    pub annotations: Vec<Annotation>,
    pub selected_id: Option<u64>,
    pub selected_ids: Vec<u64>,
    pub next_id: u64,
}
