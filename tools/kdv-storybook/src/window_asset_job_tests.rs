use super::{StorybookAssetJobKey, StorybookAssetJobKeyInput};
use katana_document_viewer::{
    DiagramViewportState, ViewerInteractionConfig, ViewerMode, ViewerSearchEngine, ViewerTaskState,
    ViewerTypographyConfig, ViewerVector, ViewerViewport,
};
use std::collections::BTreeMap;
use std::sync::mpsc;
use std::time::{Duration, Instant};

#[test]
fn asset_job_try_recv_fails_after_timeout_and_cancels_worker()
-> Result<(), Box<dyn std::error::Error>> {
    let (_sender, receiver) = mpsc::channel();
    let job = super::StorybookAssetJob::from_receiver_for_test(
        key_with_state(StateInput::default()),
        "diagram-1".to_string(),
        receiver,
        Instant::now() - Duration::from_millis(20),
        Duration::from_millis(1),
    );

    let result = match job.try_recv() {
        Some(Ok(_)) => {
            return Err(std::io::Error::other("timed out job must not look successful").into());
        }
        Some(Err(error)) => error,
        None => return Err(std::io::Error::other("timed out job must emit an error").into()),
    };

    assert!(result.contains("asset job timed out"));
    assert!(job.cancel_token.load(std::sync::atomic::Ordering::Relaxed));
    Ok(())
}

#[test]
fn asset_job_timeout_uses_default_for_missing_invalid_or_zero_env_value() {
    assert_eq!(
        Duration::from_secs(8),
        super::asset_job_timeout_from_env(None)
    );
    assert_eq!(
        Duration::from_secs(8),
        super::asset_job_timeout_from_env(Some("not-a-number"))
    );
    assert_eq!(
        Duration::from_secs(8),
        super::asset_job_timeout_from_env(Some("0"))
    );
}

#[test]
fn asset_job_timeout_accepts_env_value_and_caps_it() {
    assert_eq!(
        Duration::from_secs(30),
        super::asset_job_timeout_from_env(Some("30"))
    );
    assert_eq!(
        Duration::from_secs(60),
        super::asset_job_timeout_from_env(Some("3600"))
    );
}

fn key_for_scroll(_scroll_y: f32) -> StorybookAssetJobKey {
    key_with_state(StateInput::default())
}

fn key_with_state(input: StateInput) -> StorybookAssetJobKey {
    StorybookAssetJobKey::new(StorybookAssetJobKeyInput {
        fixture_label: "katana/sample_diagrams.md".to_string(),
        dark: true,
        mode: ViewerMode::Document,
        typography: ViewerTypographyConfig::default(),
        search: &input.search,
        diagram_viewports: &input.diagram_viewports,
        image_viewports: &input.image_viewports,
        task_state_overrides: &input.task_state_overrides,
        accordion_open_overrides: &input.accordion_open_overrides,
        viewport: ViewerViewport {
            width: 900.0,
            height: 600.0,
        },
    })
}

struct StateInput {
    search: katana_document_viewer::ViewerSearchState,
    diagram_viewports: BTreeMap<String, DiagramViewportState>,
    image_viewports: BTreeMap<String, DiagramViewportState>,
    task_state_overrides: BTreeMap<String, ViewerTaskState>,
    accordion_open_overrides: BTreeMap<String, bool>,
}

impl Default for StateInput {
    fn default() -> Self {
        Self {
            search: ViewerSearchEngine::state("", Vec::new(), None),
            diagram_viewports: BTreeMap::new(),
            image_viewports: BTreeMap::new(),
            task_state_overrides: BTreeMap::new(),
            accordion_open_overrides: BTreeMap::new(),
        }
    }
}

fn storybook_asset_job_with_scope(scope_key: String) -> super::StorybookAssetJob {
    let (_sender, receiver) = std::sync::mpsc::channel();
    super::StorybookAssetJob::from_receiver_for_test(
        key_with_state(StateInput::default()),
        scope_key,
        receiver,
        Instant::now(),
        Duration::from_secs(60),
    )
}

#[path = "window_asset_job_tests/channel.rs"]
mod channel;
#[path = "window_asset_job_tests/identity.rs"]
mod identity;
