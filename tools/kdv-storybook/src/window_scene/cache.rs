use super::{
    MAX_LOADED_ASSET_SCENES, StorybookAssetJobKey, StorybookFrameRenderer, StorybookHostActionHits,
    StorybookLoadedAssetScene, StorybookWindow, preview_content_width,
};

impl StorybookWindow {
    pub(super) fn replace_scene(&mut self, scene: crate::preview::PreviewScene) {
        StorybookFrameRenderer::prewarm_theme(&scene.theme);
        self.scene = Some(scene);
        self.invalidate_scene_dependent_render_caches(true);
    }

    pub(super) fn replace_scene_preserving_sidebar_frame_cache(
        &mut self,
        scene: crate::preview::PreviewScene,
    ) {
        StorybookFrameRenderer::prewarm_theme(&scene.theme);
        self.scene = Some(scene);
        self.invalidate_scene_dependent_render_caches(false);
    }

    pub(super) fn invalidate_scene_dependent_render_caches(
        &mut self,
        clear_sidebar_frame_cache: bool,
    ) {
        self.hovered_node_id = None;
        self.hovered_action_node_id = None;
        self.document_cursor = katana_ui_core::render_model::UiCursor::Default;
        self.frame_cache = None;
        self.document_interaction_surface_cache = None;
        self.sidebar_interaction_cache = None;
        self.sidebar_interaction_surface_cache = None;
        if clear_sidebar_frame_cache {
            self.sidebar_frame_cache.clear();
        }
    }

    pub(super) fn loaded_asset_scene(
        &self,
        key: &StorybookAssetJobKey,
        scope_key: &str,
    ) -> Option<&crate::preview::PreviewScene> {
        self.loaded_asset_scenes
            .iter()
            .find(|loaded| &loaded.key == key && loaded.scope_key == scope_key)
            .map(|loaded| &loaded.scene)
    }

    pub(in crate::window) fn remember_loaded_asset_scene(
        &mut self,
        key: StorybookAssetJobKey,
        scope_key: String,
        scene: crate::preview::PreviewScene,
    ) {
        self.prewarm_loaded_scene_interaction_cache(&scene);
        if !self
            .loaded_asset_job_keys
            .iter()
            .any(|loaded| loaded == &key)
        {
            self.loaded_asset_job_keys.push(key.clone());
        }
        if let Some(loaded) = self
            .loaded_asset_scenes
            .iter_mut()
            .find(|loaded| loaded.key == key && loaded.scope_key == scope_key)
        {
            loaded.scene = scene;
            self.prune_loaded_asset_scenes();
            return;
        }
        self.loaded_asset_scenes.push(StorybookLoadedAssetScene {
            key,
            scope_key,
            scene,
        });
        self.prune_loaded_asset_scenes();
    }

    fn prune_loaded_asset_scenes(&mut self) {
        while self.loaded_asset_job_keys.len() > MAX_LOADED_ASSET_SCENES {
            let removed = self.loaded_asset_job_keys.remove(0);
            self.loaded_asset_scenes
                .retain(|loaded| loaded.key != removed);
        }
        while self.loaded_asset_scenes.len() > MAX_LOADED_ASSET_SCENES {
            let removed = self.loaded_asset_scenes.remove(0);
            self.loaded_asset_job_keys.retain(|key| key != &removed.key);
        }
    }

    fn prewarm_loaded_scene_interaction_cache(&self, scene: &crate::preview::PreviewScene) {
        if scene.mode != katana_document_viewer::ViewerMode::Document {
            return;
        }
        let (width, _) = self
            .frame_size
            .unwrap_or((self.args.width, self.args.height));
        let preview_width = preview_content_width(width);
        let _ = StorybookHostActionHits::hits_arc_for_preview_width(scene, preview_width);
        let _ = StorybookHostActionHits::node_hits_arc_for_preview_width(scene, preview_width);
    }
}
