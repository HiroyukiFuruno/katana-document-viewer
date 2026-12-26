use super::{Duration, Instant, StorybookError, StorybookWindow};
type TextSelectionEndpoints = (Option<(usize, usize)>, Option<(usize, usize)>);

const LOADED_ASSET_WAIT_TIMEOUT_ENV: &str = "KDV_STORYBOOK_LOADED_ASSET_WAIT_SECS";

impl StorybookWindow {
    pub(crate) fn wait_loaded_asset_scene_for_tests(
        &mut self,
        width: usize,
        height: usize,
    ) -> Result<(), StorybookError> {
        self.start_asset_job_for_current_viewport(width, height);
        let timeout = loaded_asset_wait_timeout_for_tests();
        let deadline = Instant::now() + timeout;
        let mut last_asset_request_count = 0usize;
        let mut last_loaded_asset_count = 0usize;
        let mut last_failed_asset_count = 0usize;
        let mut last_image_surface_count = 0usize;
        while Instant::now() <= deadline {
            if self.apply_asset_job()? && self.asset_job.is_none() {
                return Ok(());
            }
            if let Some(scene) = self.scene.as_ref() {
                last_asset_request_count = scene.asset_request_count;
                last_loaded_asset_count = scene.loaded_asset_count;
                last_failed_asset_count = scene.failed_asset_count;
                last_image_surface_count = scene.image_surface_count;
            }
            std::thread::sleep(Duration::from_millis(8));
        }
        Err(format!(
            "asset job did not complete before loaded scroll performance test within {timeout:?}: pending={last_asset_request_count} loaded={last_loaded_asset_count} failed={last_failed_asset_count} image_surfaces={last_image_surface_count} job_alive={}",
            self.asset_job.is_some()
        )
        .into())
    }

    pub(crate) fn set_text_selection_for_tests(
        &mut self,
        start: (usize, usize),
        end: (usize, usize),
    ) {
        self.text_selection_start = Some(start);
        self.text_selection_end = Some(end);
        self.frame_cache = None;
    }

    pub(crate) fn text_selection_for_tests(&self) -> TextSelectionEndpoints {
        (self.text_selection_start, self.text_selection_end)
    }

    pub(crate) fn selected_text_payload_for_tests(
        &mut self,
        width: usize,
        height: usize,
    ) -> Option<String> {
        self.selected_text_payload(width, height)
    }
}

fn loaded_asset_wait_timeout_for_tests() -> Duration {
    crate::window_asset_job::StorybookAssetJob::configured_asset_timeout(
        LOADED_ASSET_WAIT_TIMEOUT_ENV,
    )
}
