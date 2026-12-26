use super::{
    PreviewBuildAssetMode, PreviewBuildRequest, StorybookError, StorybookSceneRefreshMode,
    StorybookWindow,
};

impl StorybookWindow {
    pub(in crate::window) fn update_scene_for_refresh(
        &mut self,
        width: usize,
        height: usize,
    ) -> Result<(), StorybookError> {
        let mode = self.refresh_mode_for_current_scene();
        self.scene_refresh = StorybookSceneRefreshMode::Lazy;
        match mode {
            StorybookSceneRefreshMode::Lazy => self.update_scene_deferred_asset_job(width, height),
            StorybookSceneRefreshMode::Loaded => self.update_scene_loaded(width, height),
        }
    }

    pub(in crate::window) fn update_scene(
        &mut self,
        width: usize,
        height: usize,
    ) -> Result<(), StorybookError> {
        self.update_scene_with_asset_job_mode(width, height, true)
    }

    pub(in crate::window) fn update_scene_deferred_asset_job(
        &mut self,
        width: usize,
        height: usize,
    ) -> Result<(), StorybookError> {
        self.update_scene_with_asset_job_mode(width, height, false)
    }

    fn update_scene_with_asset_job_mode(
        &mut self,
        width: usize,
        height: usize,
        start_asset_job_now: bool,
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
            asset_mode: PreviewBuildAssetMode::Lazy,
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
                asset_mode: PreviewBuildAssetMode::Lazy,
                attach_surface: false,
                export_surface: false,
            })?;
        }
        self.replace_scene_preserving_sidebar_frame_cache(scene);
        if start_asset_job_now {
            self.start_asset_job(fixture, viewport);
        } else {
            self.deferred_asset_job = self
                .scene
                .as_ref()
                .is_some_and(|scene| scene.asset_request_count > 0);
            if !self.deferred_asset_job {
                self.asset_job = None;
            }
        }
        Ok(())
    }
}
