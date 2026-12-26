use super::mouse_host_action::StorybookHostActionHits;
use super::mouse_test_support::{
    WINDOW_HEIGHT, WINDOW_WIDTH, direct_image_controls_scene, pointer_for_link,
    pointer_for_media_action, pointer_for_task, sample_basic_scene, sample_diagram_controls_scene,
};
use super::{StorybookMouse, StorybookMouseButton, StorybookPointer};
use crate::catalog::StorybookFixture;
use crate::layout::{StorybookPreviewArea, preview_content_height, preview_content_width};
use crate::preview::PreviewBuilder;
use crate::preview_build_request::{PreviewBuildAssetMode, PreviewBuildRequest};
use katana_document_viewer::{
    DiagramControlCommand, DocumentViewerCommand, ImageControlAction, SlideshowCommand,
    ViewerCommand, ViewerInteractionConfig, ViewerSlideshowControlAction, ViewerTaskState,
};
use katana_document_viewer::{ViewerMode, ViewerSearchState, ViewerViewport};
use katana_ui_core::render_model::{UiTaskMarker, UiTextSpanAction};
use katana_ui_core_storybook::UiTreeHostActionHit;
use std::path::PathBuf;

fn build_scroll_independent_scene(
    path: &str,
) -> Result<crate::preview::PreviewScene, Box<dyn std::error::Error>> {
    build_scroll_independent_scene_with_mode(path, ViewerMode::Document)
}

fn build_scroll_independent_scene_with_mode(
    path: &str,
    mode: ViewerMode,
) -> Result<crate::preview::PreviewScene, Box<dyn std::error::Error>> {
    let fixture = StorybookFixture {
        label: path.to_string(),
        path: PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../assets/fixtures/{path}")),
    };
    PreviewBuilder::default().build_scene(PreviewBuildRequest {
        fixture: &fixture,
        viewport: ViewerViewport {
            width: preview_content_width(WINDOW_WIDTH) as f32,
            height: preview_content_height(WINDOW_HEIGHT) as f32,
        },
        dark: true,
        theme: None,
        interaction: ViewerInteractionConfig::default(),
        mode,
        typography: Default::default(),
        search: ViewerSearchState::default(),
        diagram_viewports: Default::default(),
        image_viewports: Default::default(),
        task_state_overrides: Default::default(),
        accordion_open_overrides: Default::default(),
        copied_code_node_ids: Default::default(),
        asset_mode: PreviewBuildAssetMode::VisibleAndNearViewport,
        attach_surface: false,
        export_surface: false,
    })
}

fn scrolled_visible_link_hit(
    scene: &crate::preview::PreviewScene,
) -> Result<(UiTreeHostActionHit, f32), Box<dyn std::error::Error>> {
    let viewport_height = preview_content_height(WINDOW_HEIGHT) as f32;
    StorybookHostActionHits::hits(scene, WINDOW_WIDTH)
        .into_iter()
        .filter(|hit| hit.action.text_span_action().is_some())
        .filter_map(|hit| {
            let (_, center_y) = hit.center_point();
            let root_offset = (center_y - viewport_height / 2.0).max(1.0);
            link_hit_is_visible(&hit, root_offset).then_some((hit, root_offset))
        })
        .next()
        .ok_or_else(|| std::io::Error::other("missing visible link host action").into())
}

fn link_hit_is_visible(hit: &UiTreeHostActionHit, root_offset: f32) -> bool {
    let Some(UiTextSpanAction::OpenLink { .. }) = hit.action.text_span_action() else {
        return false;
    };
    let (_, center_y) = hit.center_point();
    let center_y = center_y - root_offset;
    center_y > 0.0 && center_y < preview_content_height(WINDOW_HEIGHT) as f32
}

fn pointer_for_visible_hit(hit: &UiTreeHostActionHit, root_offset: f32) -> StorybookPointer {
    pointer_for_host_action_hit(hit, root_offset)
}

fn pointer_for_host_action_hit(hit: &UiTreeHostActionHit, root_offset: f32) -> StorybookPointer {
    let (center_x, center_y) = hit.center_point();
    let area = StorybookPreviewArea::for_window(WINDOW_WIDTH, WINDOW_HEIGHT, root_offset);
    let (x, y) = area.canvas_point_for_document_point(center_x, center_y);
    StorybookPointer::new(x, y, StorybookMouseButton::Left)
}

#[path = "mouse_tests/links_tests.rs"]
mod links;

#[path = "mouse_tests/tasks_tests.rs"]
mod tasks;

#[path = "mouse_tests/controls_tests.rs"]
mod controls;

use controls::task_row_body_hit;

#[path = "mouse_tests/diagram_commands_tests.rs"]
mod diagram_commands;

use diagram_commands::assert_diagram_control_command;
