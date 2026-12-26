use super::{
    StorybookAssetJob, StorybookAssetJobKey, StorybookError, StorybookFixture, StorybookWindow,
    ViewerViewport,
};

impl StorybookWindow {
    pub(super) fn start_asset_job(&mut self, fixture: StorybookFixture, viewport: ViewerViewport) {
        let Some(scene) = self.scene.as_ref() else {
            return;
        };
        if scene.asset_request_count == 0 {
            self.asset_job = None;
            return;
        }
        let key = self.asset_job_key(&fixture.label, viewport);
        let scope_key = scene.asset_request_key.clone();
        if self
            .loaded_asset_job_keys
            .iter()
            .any(|loaded| loaded == &key)
            && let Some(scene) = self.loaded_asset_scene(&key, &scope_key)
        {
            self.replace_scene_preserving_sidebar_frame_cache(scene.clone());
            self.asset_job = None;
            return;
        }
        if let Some(job) = self.asset_job.as_ref() {
            if job.key() == &key && job.covers_scope(&scope_key) {
                return;
            }
            job.cancel();
        }
        self.asset_job = Some(StorybookAssetJob::spawn(
            self.preview.clone(),
            crate::window_asset_job::StorybookAssetJobRequest {
                key,
                scope_key,
                fixture,
                viewport,
                dark: self.dark,
                interaction: self.interaction.clone(),
                mode: self.mode.clone(),
                typography: self.typography,
                search: self.search.clone(),
                diagram_viewports: self.diagram_viewports.clone(),
                image_viewports: self.image_viewports.clone(),
                task_state_overrides: self.task_state_overrides.clone(),
                accordion_open_overrides: self.accordion_open_overrides.clone(),
                copied_code_node_ids: self.copied_code_node_ids.clone(),
            },
        ));
    }

    pub(in crate::window) fn start_asset_job_for_current_viewport(
        &mut self,
        width: usize,
        height: usize,
    ) {
        let fixture = self.catalog.fixtures[self.selected_index].clone();
        let viewport = self.viewport(width, height);
        self.deferred_asset_job = false;
        self.start_asset_job(fixture, viewport);
    }

    pub(in crate::window) fn start_deferred_asset_job_for_current_viewport(
        &mut self,
        width: usize,
        height: usize,
    ) {
        if !self.deferred_asset_job {
            return;
        }
        self.start_asset_job_for_current_viewport(width, height);
    }

    pub(in crate::window) fn apply_asset_job(&mut self) -> Result<bool, StorybookError> {
        let Some((expected_key, expected_scope_key, result)) =
            self.asset_job.as_ref().and_then(|job| {
                job.try_recv()
                    .map(|result| (job.key().clone(), job.scope_key().to_string(), result))
            })
        else {
            return Ok(false);
        };
        if expected_key != self.current_asset_job_key() {
            if let Some(job) = self.asset_job.as_ref() {
                job.cancel();
            }
            self.asset_job = None;
            let (width, height) = self
                .frame_size
                .unwrap_or((self.args.width, self.args.height));
            self.start_asset_job_for_current_viewport(width, height);
            return Ok(false);
        }
        let event = match result {
            Ok(event) => event,
            Err(error) => {
                return self.apply_asset_job_error(expected_key, expected_scope_key, error);
            }
        };
        self.replace_scene(event.scene.clone());
        if event.complete {
            self.asset_job = None;
            self.remember_loaded_asset_scene(expected_key, expected_scope_key, event.scene);
        }
        Ok(true)
    }

    fn apply_asset_job_error(
        &mut self,
        expected_key: StorybookAssetJobKey,
        expected_scope_key: String,
        error: String,
    ) -> Result<bool, StorybookError> {
        eprintln!("[kdv-storybook] asset job failed: {error}");
        if let Some(job) = self.asset_job.as_ref() {
            job.cancel();
        }
        self.asset_job = None;
        self.deferred_asset_job = false;
        let Some(scene) = self.scene.as_mut() else {
            return Ok(false);
        };
        let failed_count = scene.asset_request_count.max(1);
        scene.failed_asset_count += failed_count;
        scene.asset_request_count = 0;
        scene.asset_request_key.clear();
        let failed_scene = scene.clone();
        self.remember_loaded_asset_scene(expected_key, expected_scope_key, failed_scene);
        self.invalidate_scene_dependent_render_caches(true);
        Ok(true)
    }
}
