use crate::preview::PreviewScene;
use crate::sidebar_hit::SidebarInteraction;
use crate::window::window_sidebar_frame_cache::StorybookSidebarFrameCacheKey;
use crate::window_asset_job::StorybookAssetJobKey;
pub(super) use frame_cache::StorybookFrameCache;
use katana_ui_core_storybook::{UiTreeHostActionHit, UiTreeNodeHit};
use std::sync::Arc;

pub(super) const MAX_LOADED_ASSET_SCENES: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct StorybookPointerPosition {
    pub(super) x: i32,
    pub(super) y: i32,
}

impl StorybookPointerPosition {
    pub(super) fn new(x: f32, y: f32) -> Self {
        Self {
            x: x.round() as i32,
            y: y.round() as i32,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct StorybookSidebarInteractionCache {
    pointer: StorybookPointerPosition,
    width: usize,
    height: usize,
    key: StorybookSidebarFrameCacheKey,
    interaction: SidebarInteraction,
}

#[derive(Debug, Clone)]
pub(super) struct StorybookDocumentInteractionSurfaceCache {
    width: usize,
    height: usize,
    scroll_y_bits: u32,
    scene_key: String,
    pub(super) hits: Arc<Vec<UiTreeHostActionHit>>,
    pub(super) node_hits: Vec<UiTreeNodeHit>,
}

impl StorybookDocumentInteractionSurfaceCache {
    pub(super) fn new(
        width: usize,
        height: usize,
        scroll_y: f32,
        scene: &PreviewScene,
        hits: Arc<Vec<UiTreeHostActionHit>>,
        node_hits: Vec<UiTreeNodeHit>,
    ) -> Self {
        Self {
            width,
            height,
            scroll_y_bits: scroll_y.round().max(0.0).to_bits(),
            scene_key: Self::scene_key(scene),
            hits,
            node_hits,
        }
    }

    pub(super) fn matches(
        &self,
        width: usize,
        height: usize,
        scroll_y: f32,
        scene: &PreviewScene,
    ) -> bool {
        self.width == width
            && self.height == height
            && self.scroll_y_bits == scroll_y.round().max(0.0).to_bits()
            && self.scene_key == Self::scene_key(scene)
    }

    fn scene_key(scene: &PreviewScene) -> String {
        format!(
            "{}:{}:{}:{}:{}:{}:{}:{}",
            scene.document_id,
            scene.node_count,
            scene.content_height.to_bits(),
            scene.loaded_asset_count,
            scene.failed_asset_count,
            scene.image_surface_count,
            scene.asset_request_count,
            scene.slideshow_current_page
        )
    }
}

impl StorybookSidebarInteractionCache {
    pub(super) fn new(
        pointer: StorybookPointerPosition,
        width: usize,
        height: usize,
        key: StorybookSidebarFrameCacheKey,
        interaction: SidebarInteraction,
    ) -> Self {
        Self {
            pointer,
            width,
            height,
            key,
            interaction,
        }
    }

    pub(super) fn interaction_for(
        &self,
        pointer: StorybookPointerPosition,
        width: usize,
        height: usize,
        key: &StorybookSidebarFrameCacheKey,
    ) -> Option<SidebarInteraction> {
        if self.pointer == pointer
            && self.width == width
            && self.height == height
            && self.key == *key
        {
            return Some(self.interaction.clone());
        }
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum StorybookSceneRefreshMode {
    Lazy,
    Loaded,
}

#[derive(Clone)]
pub(super) struct StorybookLoadedAssetScene {
    pub(super) key: StorybookAssetJobKey,
    pub(super) scope_key: String,
    pub(super) scene: PreviewScene,
}

#[path = "window_types/frame_cache.rs"]
mod frame_cache;
#[cfg(test)]
#[path = "window_types/tests.rs"]
mod tests;
