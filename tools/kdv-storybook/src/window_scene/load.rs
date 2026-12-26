use super::{PreviewBuildAssetMode, PreviewBuildRequest, StorybookError, StorybookWindow};

impl StorybookWindow {
    pub(in crate::window) fn update_scene_loaded(
        &mut self,
        width: usize,
        height: usize,
    ) -> Result<(), StorybookError> {
        let preserve_bottom_anchor = self.is_scroll_y_at_current_scene_bottom();
        self.update_frame_size(width, height);
        let fixture = self.catalog.fixtures[self.selected_index].clone();
        let viewport = self.viewport(width, height);
        let mut scene = self.preview.build_scene(PreviewBuildRequest {
            fixture: &fixture,
            viewport,
            dark: self.dark,
            theme: None,
            interaction: self.interaction.clone(),
            mode: self.mode.clone(),
            typography: self.typography,
            search: self.search.clone(),
            diagram_viewports: self.diagram_viewports.clone(),
            image_viewports: self.image_viewports.clone(),
            task_state_overrides: self.task_state_overrides.clone(),
            accordion_open_overrides: self.accordion_open_overrides.clone(),
            copied_code_node_ids: self.copied_code_node_ids.clone(),
            asset_mode: PreviewBuildAssetMode::VisibleAndNearViewport,
            attach_surface: false,
            export_surface: false,
        })?;
        if self.apply_scene_scroll_bounds(
            scene.content_height,
            viewport.height,
            preserve_bottom_anchor,
        ) {
            scene = self.preview.build_scene(PreviewBuildRequest {
                fixture: &fixture,
                viewport,
                dark: self.dark,
                theme: None,
                interaction: self.interaction.clone(),
                mode: self.mode.clone(),
                typography: self.typography,
                search: self.search.clone(),
                diagram_viewports: self.diagram_viewports.clone(),
                image_viewports: self.image_viewports.clone(),
                task_state_overrides: self.task_state_overrides.clone(),
                accordion_open_overrides: self.accordion_open_overrides.clone(),
                copied_code_node_ids: self.copied_code_node_ids.clone(),
                asset_mode: PreviewBuildAssetMode::VisibleAndNearViewport,
                attach_surface: false,
                export_surface: false,
            })?;
        }
        let key = self.asset_job_key(&fixture.label, viewport);
        let scope_key = scene.asset_request_key.clone();
        self.replace_scene_preserving_sidebar_frame_cache(scene.clone());
        self.remember_loaded_asset_scene(key, scope_key, scene);
        self.asset_job = None;
        self.deferred_asset_job = false;
        Ok(())
    }
}
