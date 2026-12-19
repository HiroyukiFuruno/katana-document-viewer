use super::StorybookHostActionHits;
use crate::mouse::DocumentPoint;
use crate::preview::PreviewScene;
use crate::preview_theme_bridge::KucThemeBridge;
use katana_ui_core_storybook::{
    UiTreeHitRect, UiTreeHostActionHit, UiTreeNodeHit, UiTreeRenderArea,
};
use std::sync::Arc;

impl StorybookHostActionHits {
    pub(crate) fn viewport_hits_for_preview_width(
        scene: &PreviewScene,
        preview_width: usize,
        preview_height: usize,
        scroll_y: f32,
    ) -> Arc<Vec<UiTreeHostActionHit>> {
        let (hits, _) = Self::viewport_interaction_hits_for_preview_width(
            scene,
            preview_width,
            preview_height,
            scroll_y,
        );
        hits
    }

    pub(crate) fn viewport_interaction_hits_for_preview_width(
        scene: &PreviewScene,
        preview_width: usize,
        preview_height: usize,
        scroll_y: f32,
    ) -> (Arc<Vec<UiTreeHostActionHit>>, Vec<UiTreeNodeHit>) {
        let slideshow = scene.mode == katana_document_viewer::ViewerMode::Slideshow;
        let effective_scroll_y = DocumentPoint::effective_scroll_y(scene, scroll_y);
        let tree = if slideshow {
            Some(
                scene
                    .tree
                    .with_scroll_area_offset_y(effective_scroll_y.round().max(0.0) as u32),
            )
        } else {
            None
        };
        let root = tree
            .as_ref()
            .map_or_else(|| scene.tree.root(), |tree| tree.root());
        if !slideshow
            && !scene.fullscreen_diagram_active()
            && scene.tree.root().props().scroll_area.offset_y == 0
        {
            return Self::document_cached_viewport_interaction_hits_for_preview_width(
                scene,
                preview_width,
                preview_height,
                effective_scroll_y,
            );
        }
        let (hits, node_hits) = KucThemeBridge::document_host_with_typography(
            scene.theme.clone(),
            scene.document_typography,
        )
        .viewport_interaction_hits(
            root,
            UiTreeRenderArea {
                x: 0,
                y: 0,
                width: preview_width,
                height: preview_height.max(1),
                scroll_y: if slideshow || scene.fullscreen_diagram_active() {
                    0.0
                } else {
                    Self::render_scroll_delta(scene, scroll_y)
                },
            },
        );
        if slideshow {
            return (Arc::new(hits), node_hits);
        }
        let hits = Arc::new(
            hits.into_iter()
                .map(|mut hit| {
                    hit.rect = Self::viewport_rect_to_document_rect(hit.rect, effective_scroll_y);
                    hit
                })
                .collect(),
        );
        let node_hits = node_hits
            .into_iter()
            .map(|mut hit| {
                hit.rect = Self::viewport_rect_to_document_rect(hit.rect, effective_scroll_y);
                hit
            })
            .collect();
        (hits, node_hits)
    }

    fn document_cached_viewport_interaction_hits_for_preview_width(
        scene: &PreviewScene,
        preview_width: usize,
        preview_height: usize,
        effective_scroll_y: f32,
    ) -> (Arc<Vec<UiTreeHostActionHit>>, Vec<UiTreeNodeHit>) {
        let hits = Arc::new(
            Self::hits_arc_for_preview_width(scene, preview_width)
                .iter()
                .filter_map(|hit| {
                    let mut hit = hit.clone();
                    hit.rect = Self::document_rect_clipped_to_viewport(
                        hit.rect,
                        effective_scroll_y,
                        preview_height,
                    )?;
                    Some(hit)
                })
                .collect(),
        );
        let node_hits = Self::node_hits_arc_for_preview_width(scene, preview_width)
            .iter()
            .filter_map(|hit| {
                let mut hit = hit.clone();
                hit.rect = Self::document_rect_clipped_to_viewport(
                    hit.rect,
                    effective_scroll_y,
                    preview_height,
                )?;
                Some(hit)
            })
            .collect();
        (hits, node_hits)
    }

    fn render_scroll_delta(scene: &PreviewScene, requested_scroll_y: f32) -> f32 {
        let tree_offset = scene.tree.root().props().scroll_area.offset_y as f32;
        (requested_scroll_y - tree_offset).max(0.0)
    }

    fn viewport_rect_to_document_rect(
        mut rect: UiTreeHitRect,
        effective_scroll_y: f32,
    ) -> UiTreeHitRect {
        rect.y = rect
            .y
            .saturating_add(effective_scroll_y.round().max(0.0) as usize);
        rect
    }

    fn document_rect_clipped_to_viewport(
        rect: UiTreeHitRect,
        effective_scroll_y: f32,
        preview_height: usize,
    ) -> Option<UiTreeHitRect> {
        let viewport_top = effective_scroll_y.round().max(0.0) as usize;
        let viewport_bottom = viewport_top.saturating_add(preview_height.max(1));
        let rect_bottom = rect.y.saturating_add(rect.height);
        let visible_top = rect.y.max(viewport_top);
        let visible_bottom = rect_bottom.min(viewport_bottom);
        if visible_bottom <= visible_top {
            return None;
        }
        Some(UiTreeHitRect {
            x: rect.x,
            y: visible_top,
            width: rect.width,
            height: visible_bottom.saturating_sub(visible_top),
        })
    }
}
