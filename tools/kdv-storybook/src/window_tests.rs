use super::window_loop::{FrameLoopChanges, should_update_document_hover_for_loop};
use super::{
    MAX_LOADED_ASSET_SCENES, StorybookDocumentInteractionSurfaceCache, StorybookFrameCache,
    StorybookLoadedAssetScene, StorybookWindow,
};
use crate::args::StorybookArgs;
use crate::canvas::Canvas;
use crate::catalog::{FixtureCatalog, StorybookFixture};
use crate::frame::{FrameRenderRequest, StorybookFrameRenderer};
use crate::frame_pixel_guard::StorybookFramePixelGuard;
use crate::layout::{
    SIDEBAR_WIDTH, StorybookPreviewArea, preview_content_height, preview_content_width,
    sidebar_content_height, sidebar_content_width,
};
use crate::mouse::{StorybookHostActionHits, StorybookMouseButton, StorybookPointer};
use crate::preview::PreviewBuilder;
use crate::settings_action::StorybookSettingsField;
use crate::sidebar::StorybookSidebar;
use crate::sidebar_hit::SidebarHitResult;
use crate::sidebar_test_support::{
    StorybookFileTreeItemPointRequest, StorybookSettingsFieldHitRequest,
    StorybookSettingsSectionHitRequest,
};
use crate::smoke_assertions::StorybookSmokeAssertions;
use crate::window_asset_job::{StorybookAssetJob, StorybookAssetJobKey, StorybookAssetJobKeyInput};
use katana_document_viewer::{
    DiagramRenderEngine, DiagramRenderRequest, RenderedDiagram, ViewerMode,
    ViewerSlideshowControlAction, ViewerViewport,
};
use katana_ui_core::molecule::{FileTreeAction, SettingsListAction};
use katana_ui_core::render_model::{UiCursor, UiNode, UiNodeId};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

struct InteractionSettingCase {
    field: StorybookSettingsField,
    rebuilds_scene: bool,
}

impl InteractionSettingCase {
    const fn new(field: StorybookSettingsField, rebuilds_scene: bool) -> Self {
        Self {
            field,
            rebuilds_scene,
        }
    }
}

#[path = "window_tests/asset_cache.rs"]
mod asset_cache;
#[path = "window_tests/completed_assets.rs"]
mod completed_assets;
#[path = "window_tests/file_tree.rs"]
mod file_tree;
#[path = "window_tests/first_frame.rs"]
mod first_frame;
#[path = "window_tests/frame_lifecycle.rs"]
mod frame_lifecycle;
#[path = "window_tests/image_scenes.rs"]
mod image_scenes;
#[path = "window_tests/pending_assets.rs"]
mod pending_assets;
#[path = "window_tests/scene_queries.rs"]
mod scene_queries;
#[path = "window_tests/scroll_bounds.rs"]
mod scroll_bounds;
#[path = "window_tests/scroll_cache.rs"]
mod scroll_cache;
#[path = "window_tests/selection_feedback.rs"]
mod selection_feedback;
#[path = "window_tests/selection_regions.rs"]
mod selection_regions;
#[path = "window_tests/sidebar_interaction.rs"]
mod sidebar_interaction;
#[path = "window_tests/sidebar_settings.rs"]
mod sidebar_settings;
#[path = "window_tests/slideshow_mode.rs"]
mod slideshow_mode;
#[path = "window_tests/slideshow_navigation.rs"]
mod slideshow_navigation;
#[path = "window_tests/streaming.rs"]
mod streaming;
#[path = "window_tests/text_runs.rs"]
mod text_runs;
#[path = "window_tests/theme_cache.rs"]
mod theme_cache;
use scene_queries::{
    assert_preview_scroll_within_scene, asset_key_for_fixture_scroll, asset_key_for_scroll,
    slideshow_action_pointer, slideshow_max_page, slideshow_storybook_at_first_page,
    storybook_scene_mode, storybook_scene_theme_id,
};
#[path = "window_tests/sidebar_targets.rs"]
mod sidebar_targets;
use sidebar_targets::{
    settings_field_click_point, settings_section_click_point, tree_directory_click_point,
    tree_fixture_click_point,
};
#[path = "window_tests/fixtures.rs"]
mod fixtures;
use fixtures::{
    TextDiagramEngine, catalog_with, catalog_with_many_katana_labels, catalog_with_real_labels,
    frame_render_request, node_role_count, pixel_diff_count, scene_contains_label,
    scene_document_id, temp_markdown_fixture,
};
