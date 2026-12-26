use super::{
    MAX_LOADED_ASSET_SCENES, StorybookError, StorybookLoadedAssetScene, StorybookSceneRefreshMode,
    StorybookWindow,
};
use crate::catalog::StorybookFixture;
use crate::frame::StorybookFrameRenderer;
use crate::layout::{StorybookPreviewArea, preview_content_width};
use crate::mouse::StorybookHostActionHits;
use crate::preview_build_request::{PreviewBuildAssetMode, PreviewBuildRequest};
use crate::window_asset_job::{StorybookAssetJob, StorybookAssetJobKey, StorybookAssetJobKeyInput};
use katana_document_viewer::ViewerViewport;

impl StorybookWindow {
    fn refresh_mode_for_current_scene(&self) -> StorybookSceneRefreshMode {
        if self.scene_refresh == StorybookSceneRefreshMode::Loaded {
            return StorybookSceneRefreshMode::Loaded;
        }
        if self.current_scene_has_resolved_assets() {
            return StorybookSceneRefreshMode::Loaded;
        }
        StorybookSceneRefreshMode::Lazy
    }

    pub(super) fn current_scene_has_resolved_assets(&self) -> bool {
        self.scene.as_ref().is_some_and(|scene| {
            scene.asset_request_count == 0
                && (scene.loaded_asset_count > 0
                    || scene.failed_asset_count > 0
                    || scene.image_surface_count > 0)
        })
    }

    fn viewport(&self, width: usize, height: usize) -> ViewerViewport {
        if self
            .diagram_viewports
            .values()
            .any(|state| state.fullscreen_open)
        {
            return ViewerViewport {
                width: width as f32,
                height: height as f32,
            };
        }
        let area = StorybookPreviewArea::for_window(width, height, self.scroll_y);
        ViewerViewport {
            width: area.width as f32,
            height: area.height as f32,
        }
    }

    pub(super) fn invalidate_lazy_scene(&mut self, clear_loaded_asset_keys: bool) {
        self.scene = None;
        self.asset_job = None;
        self.deferred_asset_job = false;
        self.hovered_node_id = None;
        self.hovered_action_node_id = None;
        self.frame_cache = None;
        self.sidebar_interaction_cache = None;
        self.sidebar_interaction_surface_cache = None;
        self.scene_refresh = StorybookSceneRefreshMode::Lazy;
        if clear_loaded_asset_keys {
            self.loaded_asset_job_keys.clear();
            self.loaded_asset_scenes.clear();
        }
    }

    pub(super) fn invalidate_lazy_scene_preserving_asset_job(&mut self) {
        self.scene = None;
        self.deferred_asset_job = false;
        self.hovered_node_id = None;
        self.hovered_action_node_id = None;
        self.frame_cache = None;
        self.sidebar_interaction_cache = None;
        self.sidebar_interaction_surface_cache = None;
        self.scene_refresh = StorybookSceneRefreshMode::Lazy;
    }

    pub(super) fn invalidate_loaded_scene(&mut self) {
        self.scene = None;
        self.asset_job = None;
        self.deferred_asset_job = false;
        self.hovered_node_id = None;
        self.hovered_action_node_id = None;
        self.frame_cache = None;
        self.sidebar_interaction_cache = None;
        self.sidebar_interaction_surface_cache = None;
        self.scene_refresh = StorybookSceneRefreshMode::Loaded;
    }

    fn current_asset_job_key(&self) -> StorybookAssetJobKey {
        let fixture_label = self.catalog.fixtures[self.selected_index].label.clone();
        let (width, height) = self
            .frame_size
            .unwrap_or((self.args.width, self.args.height));
        self.asset_job_key(&fixture_label, self.viewport(width, height))
    }

    fn asset_job_key(&self, fixture_label: &str, viewport: ViewerViewport) -> StorybookAssetJobKey {
        StorybookAssetJobKey::new(StorybookAssetJobKeyInput {
            fixture_label: fixture_label.to_string(),
            dark: self.dark,
            mode: self.mode.clone(),
            typography: self.typography,
            search: &self.search,
            diagram_viewports: &self.diagram_viewports,
            image_viewports: &self.image_viewports,
            task_state_overrides: &self.task_state_overrides,
            accordion_open_overrides: &self.accordion_open_overrides,
            viewport,
        })
    }
}

#[path = "window_scene/cache.rs"]
mod cache;
#[path = "window_scene/jobs.rs"]
mod jobs;
#[path = "window_scene/load.rs"]
mod load;
#[path = "window_scene/refresh.rs"]
mod refresh;
