use super::StorybookHostActionHits;
use crate::layout::{preview_content_width, preview_viewport_height};
use crate::preview::PreviewScene;
use crate::preview_theme_bridge::KucThemeBridge;
use katana_ui_core_storybook::{UiTreeHostActionHit, UiTreeNodeHit, UiTreeRenderArea};
use std::sync::Arc;

impl StorybookHostActionHits {
    pub(crate) fn interaction_width(scene: &PreviewScene, window_width: usize) -> usize {
        if scene.fullscreen_diagram_active() {
            return window_width.max(1);
        }
        preview_content_width(window_width)
    }

    pub(crate) fn interaction_height(scene: &PreviewScene, window_height: usize) -> usize {
        if scene.fullscreen_diagram_active() {
            return window_height.max(1);
        }
        preview_viewport_height(window_height)
    }

    pub(crate) fn hits(scene: &PreviewScene, window_width: usize) -> Vec<UiTreeHostActionHit> {
        Self::hits_for_preview_width(scene, Self::interaction_width(scene, window_width))
    }

    pub(crate) fn hits_for_preview_width(
        scene: &PreviewScene,
        preview_width: usize,
    ) -> Vec<UiTreeHostActionHit> {
        Self::hits_arc_for_preview_width(scene, preview_width)
            .as_ref()
            .clone()
    }

    pub(crate) fn hits_arc_for_preview_width(
        scene: &PreviewScene,
        preview_width: usize,
    ) -> Arc<Vec<UiTreeHostActionHit>> {
        scene.host_action_cache.hits_or_insert(preview_width, || {
            KucThemeBridge::document_host_with_typography(
                scene.theme.clone(),
                scene.document_typography,
            )
            .document_host_action_hits(
                scene.tree.root(),
                UiTreeRenderArea {
                    x: 0,
                    y: 0,
                    width: preview_width,
                    height: scene.content_height.ceil().max(1.0) as usize,
                    scroll_y: 0.0,
                },
            )
        })
    }

    pub(crate) fn node_hits_arc_for_preview_width(
        scene: &PreviewScene,
        preview_width: usize,
    ) -> Arc<Vec<UiTreeNodeHit>> {
        scene
            .host_action_cache
            .node_hits_or_insert(preview_width, || {
                Self::viewport_node_hits(scene, preview_width, scene.content_height, 0.0)
            })
    }

    fn viewport_node_hits(
        scene: &PreviewScene,
        preview_width: usize,
        preview_height: f32,
        scroll_y: f32,
    ) -> Vec<UiTreeNodeHit> {
        KucThemeBridge::document_host_with_typography(
            scene.theme.clone(),
            scene.document_typography,
        )
        .viewport_node_hits(
            scene.tree.root(),
            UiTreeRenderArea {
                x: 0,
                y: 0,
                width: preview_width,
                height: preview_height.ceil().max(1.0) as usize,
                scroll_y,
            },
        )
    }
}
