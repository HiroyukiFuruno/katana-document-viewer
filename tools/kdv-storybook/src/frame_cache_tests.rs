use super::{
    FileTreeState, FrameRenderRequest, FrameSidebarCacheKey, StorybookFixture,
    StorybookSettingsState, StorybookSidebarScroll, ViewerInteractionConfig,
    ViewerTypographyConfig,
};
use crate::layout::SIDEBAR_WIDTH;
use std::path::PathBuf;

#[test]
fn sidebar_cache_key_ignores_preview_only_frame_state() {
    let fixtures = fixtures();
    let settings = StorybookSettingsState::default();
    let interaction = ViewerInteractionConfig::default();
    let first = request(&fixtures, &settings, &interaction, 0, 0.0, "none");
    let second = request(&fixtures, &settings, &interaction, 0, 240.0, "copied");

    assert!(
        FrameSidebarCacheKey::from_request(&first) == FrameSidebarCacheKey::from_request(&second)
    );
}

#[test]
fn sidebar_cache_key_keeps_selected_fixture_identity() {
    let fixtures = fixtures();
    let settings = StorybookSettingsState::default();
    let interaction = ViewerInteractionConfig::default();
    let first = request(&fixtures, &settings, &interaction, 0, 0.0, "none");
    let second = request(&fixtures, &settings, &interaction, 1, 0.0, "none");

    assert!(
        FrameSidebarCacheKey::from_request(&first) != FrameSidebarCacheKey::from_request(&second)
    );
}

fn request<'a>(
    fixtures: &'a [StorybookFixture],
    settings: &'a StorybookSettingsState,
    interaction: &'a ViewerInteractionConfig,
    selected_index: usize,
    scroll_y: f32,
    last_command_label: &'a str,
) -> FrameRenderRequest<'a> {
    FrameRenderRequest {
        width: SIDEBAR_WIDTH + 640,
        height: 720,
        fixtures,
        selected_index,
        scene: None,
        scroll_y,
        sidebar_scroll: StorybookSidebarScroll::default(),
        file_tree_state: FileTreeState::default(),
        settings_state: settings,
        dark: false,
        interaction,
        typography: ViewerTypographyConfig::default(),
        last_command_label,
        task_context_menu: None,
        hovered_node_id: None,
        hovered_action_node_id: None,
        animation_phase: 0,
    }
}

fn fixtures() -> Vec<StorybookFixture> {
    vec![
        StorybookFixture {
            label: "first.md".to_string(),
            path: PathBuf::from("first.md"),
        },
        StorybookFixture {
            label: "second.md".to_string(),
            path: PathBuf::from("second.md"),
        },
    ]
}
