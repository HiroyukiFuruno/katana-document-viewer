use super::{
    Arc, AssertUnwindSafe, AtomicBool, FIRST_FRAME_ASSET_JOB_DELAY, Instant, Ordering,
    PreviewAssetSceneEvent, PreviewBuildAssetMode, PreviewBuildRequest, PreviewBuilder, Sender,
    StorybookAssetJob, StorybookAssetJobRequest, asset_job_timeout, catch_unwind, channel,
};

impl StorybookAssetJob {
    #[must_use]
    pub fn spawn(preview: PreviewBuilder, request: StorybookAssetJobRequest) -> Self {
        let (sender, receiver) = channel();
        let key = request.key.clone();
        let scope_key = request.scope_key.clone();
        let cancel_token = Arc::new(AtomicBool::new(false));
        let worker_cancel_token = cancel_token.clone();
        std::thread::spawn(move || {
            let send_failure_cancel_token = worker_cancel_token.clone();
            let result = catch_unwind(AssertUnwindSafe(|| {
                std::thread::sleep(FIRST_FRAME_ASSET_JOB_DELAY);
                if worker_cancel_token.load(Ordering::Relaxed) {
                    return Ok(());
                }
                preview.build_incremental_asset_scenes(
                    PreviewBuildRequest {
                        fixture: &request.fixture,
                        viewport: request.viewport,
                        dark: request.dark,
                        theme: None,
                        interaction: request.interaction,
                        mode: request.mode,
                        typography: request.typography,
                        search: request.search,
                        diagram_viewports: request.diagram_viewports,
                        image_viewports: request.image_viewports,
                        task_state_overrides: request.task_state_overrides,
                        accordion_open_overrides: request.accordion_open_overrides,
                        copied_code_node_ids: request.copied_code_node_ids,
                        asset_mode: PreviewBuildAssetMode::VisibleAndNearViewport,
                        attach_surface: false,
                        export_surface: false,
                    },
                    worker_cancel_token,
                    |event| sender.send(Ok(event)).map_err(|error| error.to_string()),
                )
            }));
            let send_result = match result {
                Ok(Ok(())) => Ok(()),
                Ok(Err(error)) => {
                    Self::send_build_error(&sender, &send_failure_cancel_token, error.to_string())
                }
                Err(error) => sender
                    .send(Err(Self::panic_message(error)))
                    .map_err(|error| error.to_string()),
            };
            if let Err(error) = send_result
                && let Some(message) =
                    Self::send_failure_log_message(&send_failure_cancel_token, &error)
            {
                eprintln!("{message}");
            }
        });
        Self {
            key,
            scope_key,
            receiver,
            cancel_token,
            started_at: Instant::now(),
            timeout: asset_job_timeout(),
        }
    }

    fn panic_message(error: Box<dyn std::any::Any + Send>) -> String {
        if let Some(message) = error.downcast_ref::<&str>() {
            return format!("asset job panicked: {message}");
        }
        if let Some(message) = error.downcast_ref::<String>() {
            return format!("asset job panicked: {message}");
        }
        "asset job panicked".to_string()
    }

    #[must_use]
    pub(crate) fn should_log_send_failure(cancel_token: &AtomicBool) -> bool {
        !cancel_token.load(Ordering::Relaxed)
    }

    #[must_use]
    pub(crate) fn send_failure_log_message(
        cancel_token: &AtomicBool,
        error: &str,
    ) -> Option<String> {
        if !Self::should_log_send_failure(cancel_token) {
            return None;
        }
        Some(format!(
            "[kdv-storybook] asset job result send failed: {error}"
        ))
    }

    pub(super) fn send_build_error(
        sender: &Sender<Result<PreviewAssetSceneEvent, String>>,
        cancel_token: &AtomicBool,
        error: String,
    ) -> Result<(), String> {
        if Self::is_channel_close_error(&error) {
            if let Some(message) = Self::send_failure_log_message(cancel_token, &error) {
                eprintln!("{message}");
            }
            return Ok(());
        }
        sender.send(Err(error)).map_err(|error| error.to_string())
    }

    #[must_use]
    pub(crate) fn is_channel_close_error(error: &str) -> bool {
        error.contains("sending on a closed channel")
            || error.contains("asset worker receiver disconnected")
    }
}
