//! 【截图绘制】【区域状态】明确记录区域绘制模式，仅在尚未适用分块的场景分配完整缓存

use super::EditorState;
use crate::types::{Annotation, AnnotationShape};
use tiny_skia::Pixmap;

#[derive(Default)]
pub(crate) struct State {
    pub(crate) enabled: bool,
    pub(crate) cached_annotations: bool,
    pub(crate) opaque_background: bool,
    pub(crate) native_background: bool,
    pub(crate) native_scene: bool,
    pub(crate) baked_background: bool,
}

/// 【标注渲染】【缓存需求】按annotation返回是否需要保留旧完整栅格，矩形可以使用区域合成
fn requires_cache(annotation: &Annotation) -> bool {
    if crate::features::filter::focus::enabled(annotation) {
        return false;
    }
    !matches!(annotation.shape, AnnotationShape::Rectangle { .. })
}

impl EditorState {
    /// 【截图绘制】【区域启用】将当前编辑器切换为区域绘制，释放旧整屏遮罩和标注层，无参数、无返回值
    pub(crate) fn enable_region_rendering(&mut self) {
        self.region_rendering.enabled = true;
        self.region_rendering.cached_annotations = false;
        for layer in self.dimmed.iter_mut().chain(&mut self.annotations_layer) {
            *layer = Pixmap::new(1, 1).expect("cannot allocate layer placeholder");
        }
        self.annotations_dirty = true;
    }

    /// 【标注渲染】【完整缓存】确保持久标注使用原有输出尺寸栅格，无参数、无返回值，首次分配时重建现有正文
    pub(crate) fn ensure_annotation_cache(&mut self) {
        if !self.region_rendering.enabled || self.region_rendering.cached_annotations {
            return;
        }
        self.region_rendering.cached_annotations = true;
        for (index, placement) in self.placements.iter().enumerate() {
            let (width, height) = placement.px_size();
            self.annotations_layer[index] =
                Pixmap::new(width, height).expect("cannot allocate annotation cache");
            crate::utils::transparent_pixmap::prepare_sparse(&mut self.annotations_layer[index]);
            crate::renderer::rebuild_annotations_layer(
                &mut crate::renderer::Painter::new(&mut self.annotations_layer[index])
                    .with_scale(placement.scale)
                    .with_origin(placement.offset())
                    .with_frozen_image(crate::renderer::FrozenImage::desktop(
                        &self.captures,
                        &self.placements,
                    ))
                    .with_drawing_bounds(self.selection.zone)
                    .with_text(&mut self.text.font_system, &mut self.text.swash_cache),
                &self.annotations,
                &mut self.text.editors,
                &self.filters.images,
                self.text_session
                    .as_ref()
                    .and_then(|session| session.original_id),
                None,
            );
            crate::utils::transparent_pixmap::reclaim_blank(&mut self.annotations_layer[index]);
        }
    }

    /// 【标注渲染】【提交缓存需求】按annotation准备旧栅格；返回是否应执行旧缓存正文绘制
    pub(crate) fn cache_annotation_pixels(&mut self, annotation: &Annotation) -> bool {
        if self.region_rendering.enabled && requires_cache(annotation) {
            self.ensure_annotation_cache();
        }
        !self.region_rendering.enabled || self.region_rendering.cached_annotations
    }

    /// 【截图绘制】【缓存准备】按当前正文分配必要缓存，无参数、无返回值
    pub(crate) fn prepare_region_layers(&mut self) {
        if !self.region_rendering.enabled {
            return;
        }
        self.region_rendering.baked_background = false;
        let cache = self
            .annotations
            .iter()
            .chain(self.pending.iter())
            .chain(
                self.text_session
                    .as_ref()
                    .map(|session| session.presented()),
            )
            .any(requires_cache);
        if cache {
            self.ensure_annotation_cache();
        } else if self.region_rendering.cached_annotations {
            self.region_rendering.cached_annotations = false;
            for layer in &mut self.annotations_layer {
                *layer = Pixmap::new(1, 1).expect("cannot allocate annotation placeholder");
            }
        }
    }
}
