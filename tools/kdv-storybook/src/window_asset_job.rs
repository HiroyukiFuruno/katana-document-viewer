use crate::catalog::StorybookFixture;
use crate::preview::{PreviewAssetSceneEvent, PreviewBuilder};
use crate::preview_build_request::{PreviewBuildAssetMode, PreviewBuildRequest};
use katana_document_viewer::{
    DiagramViewportState, ViewerInteractionConfig, ViewerMode, ViewerSearchState, ViewerTaskState,
    ViewerTypographyConfig, ViewerViewport,
};
use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

const ASSET_JOB_TIMEOUT_ENV: &str = "KDV_STORYBOOK_ASSET_JOB_TIMEOUT_SECS";
const DEFAULT_ASSET_JOB_TIMEOUT_SECS: u64 = 8;
const MAX_ASSET_JOB_TIMEOUT_SECS: u64 = 60;
const FIRST_FRAME_ASSET_JOB_DELAY: Duration = Duration::from_millis(16);

pub struct StorybookAssetJob {
    key: StorybookAssetJobKey,
    scope_key: String,
    receiver: Receiver<Result<PreviewAssetSceneEvent, String>>,
    cancel_token: Arc<AtomicBool>,
    started_at: Instant,
    timeout: Duration,
}

pub struct StorybookAssetJobRequest {
    pub key: StorybookAssetJobKey,
    pub scope_key: String,
    pub fixture: StorybookFixture,
    pub viewport: ViewerViewport,
    pub dark: bool,
    pub interaction: ViewerInteractionConfig,
    pub mode: ViewerMode,
    pub typography: ViewerTypographyConfig,
    pub search: ViewerSearchState,
    pub diagram_viewports: BTreeMap<String, DiagramViewportState>,
    pub image_viewports: BTreeMap<String, DiagramViewportState>,
    pub task_state_overrides: BTreeMap<String, ViewerTaskState>,
    pub accordion_open_overrides: BTreeMap<String, bool>,
    pub copied_code_node_ids: BTreeSet<String>,
}

impl StorybookAssetJob {
    pub(crate) fn configured_asset_timeout(name: &str) -> Duration {
        match std::env::var(name) {
            Ok(value) => asset_job_timeout_from_env(Some(&value)),
            Err(std::env::VarError::NotPresent) => asset_job_timeout_from_env(None),
            Err(error) => {
                eprintln!("invalid {name}: {error}");
                asset_job_timeout_from_env(None)
            }
        }
    }

    #[must_use]
    pub fn key(&self) -> &StorybookAssetJobKey {
        &self.key
    }

    #[must_use]
    pub fn scope_key(&self) -> &str {
        &self.scope_key
    }

    #[must_use]
    pub fn try_recv(&self) -> Option<Result<PreviewAssetSceneEvent, String>> {
        if let Ok(result) = self.receiver.try_recv() {
            return Some(result);
        }
        if self.started_at.elapsed() <= self.timeout {
            return None;
        }
        self.cancel();
        Some(Err(format!(
            "asset job timed out after {}ms: scope={}",
            self.timeout.as_millis(),
            self.scope_key
        )))
    }

    pub fn cancel(&self) {
        self.cancel_token.store(true, Ordering::Relaxed);
    }

    #[must_use]
    pub fn covers_scope(&self, scope_key: &str) -> bool {
        self.scope_key == scope_key || scope_is_subset(scope_key, &self.scope_key)
    }

    #[cfg(test)]
    pub(crate) fn from_receiver_for_test(
        key: StorybookAssetJobKey,
        scope_key: String,
        receiver: Receiver<Result<PreviewAssetSceneEvent, String>>,
        started_at: Instant,
        timeout: Duration,
    ) -> Self {
        Self {
            key,
            scope_key,
            receiver,
            cancel_token: Arc::new(AtomicBool::new(false)),
            started_at,
            timeout,
        }
    }
}

impl Drop for StorybookAssetJob {
    fn drop(&mut self) {
        self.cancel();
    }
}

fn scope_is_subset(candidate: &str, current: &str) -> bool {
    let candidate_ids = scope_ids(candidate);
    if candidate_ids.is_empty() {
        return true;
    }
    let current_ids = scope_ids(current);
    candidate_ids
        .iter()
        .all(|candidate_id| current_ids.contains(candidate_id))
}

fn scope_ids(scope: &str) -> BTreeSet<&str> {
    scope
        .split(';')
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .collect()
}

#[cfg(test)]
#[path = "window_asset_job_tests.rs"]
mod tests;

pub use key::{StorybookAssetJobKey, StorybookAssetJobKeyInput};

fn asset_job_timeout() -> Duration {
    StorybookAssetJob::configured_asset_timeout(ASSET_JOB_TIMEOUT_ENV)
}

fn asset_job_timeout_from_env(value: Option<&str>) -> Duration {
    let seconds = match value.map(str::parse::<u64>).transpose() {
        Ok(Some(seconds)) if seconds > 0 => seconds.min(MAX_ASSET_JOB_TIMEOUT_SECS),
        Ok(_) => DEFAULT_ASSET_JOB_TIMEOUT_SECS,
        Err(error) => {
            eprintln!("invalid asset timeout: {error}");
            DEFAULT_ASSET_JOB_TIMEOUT_SECS
        }
    };
    Duration::from_secs(seconds)
}

#[path = "window_asset_job/key.rs"]
mod key;
#[path = "window_asset_job/worker.rs"]
mod worker;
