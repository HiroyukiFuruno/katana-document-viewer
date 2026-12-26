use super::{FrameRenderRequest, StorybookFrameRenderer};
use crate::canvas::Canvas;
use crate::catalog::StorybookFixture;
use crate::frame_pixel_guard::StorybookFramePixelGuard;
use crate::layout::{HEADER_HEIGHT, SIDEBAR_WIDTH, StorybookPreviewArea, preview_content_width};
use crate::media_host_action::StorybookMediaHostAction;
use crate::mouse::StorybookHostActionHits;
use crate::palette::StorybookPalette;
use crate::preview::{PreviewBuilder, PreviewScene};
use crate::preview_theme_bridge::KucThemeBridge;
use katana_document_viewer::{
    ViewerInteractionConfig, ViewerMediaControlKind, ViewerMode, ViewerRect, ViewerSearchEngine,
    ViewerViewport,
};
use katana_ui_core::render_model::{UiHostActionPlan, UiNode, UiNodeId};
use katana_ui_core_storybook::{
    UiTreeHostActionHit, UiTreeNodeHit, UiTreeRenderArea, UiTreeSurfaceHost,
};
use std::{collections::BTreeMap, io, path::PathBuf};

const FRAME_WIDTH: usize = 1280;
const FRAME_HEIGHT: usize = 720;
const PREVIEW_HEIGHT: f32 = 600.0;
const HOVER_BORDER_PIXEL: u32 = 0x569cd6;

thread_local! {
    static SHARED_PREVIEW_BUILDER: PreviewBuilder = PreviewBuilder::default();
}

struct FrameInteractionTestSupport;

fn node_hit_block_row_preview_bounds(
    target: &UiTreeNodeHit,
    scroll_y: f32,
    canvas: &Canvas,
) -> (usize, usize, usize, usize) {
    let preview_left = SIDEBAR_WIDTH + 16;
    let preview_top = HEADER_HEIGHT + 16;
    let preview_right = canvas.width().saturating_sub(16);
    let preview_bottom = canvas.height().saturating_sub(16);
    let left = preview_left;
    let target_y = target.rect.y as f32;
    let top = preview_top + ((target_y - scroll_y).round().max(0.0) as usize);
    let width = preview_right.saturating_sub(preview_left);
    let height = target.rect.height.max(1);
    (
        left.min(preview_right),
        top.min(preview_bottom),
        width.min(preview_right.saturating_sub(left)),
        height.min(preview_bottom.saturating_sub(top)),
    )
}

fn hover_target_preview_bounds(
    scene: &PreviewScene,
    hovered_node_id: &str,
    hit: &UiTreeNodeHit,
    scroll_y: f32,
    canvas: &Canvas,
) -> (usize, usize, usize, usize) {
    scene
        .target_for_node_id(hovered_node_id)
        .map(|target| viewer_rect_block_row_preview_bounds(target.rect, scroll_y, canvas))
        .unwrap_or_else(|| node_hit_block_row_preview_bounds(hit, scroll_y, canvas))
}

fn clipped_hover_target_preview_bounds(
    scene: &PreviewScene,
    hovered_node_id: &str,
    hit: &UiTreeNodeHit,
    scroll_y: f32,
    canvas: &Canvas,
) -> (usize, usize, usize, usize) {
    scene
        .target_for_node_id(hovered_node_id)
        .map(|target| clipped_viewer_rect_block_row_preview_bounds(target.rect, scroll_y, canvas))
        .unwrap_or_else(|| clipped_node_hit_block_row_preview_bounds(hit, scroll_y, canvas))
}

fn viewer_rect_block_row_preview_bounds(
    rect: ViewerRect,
    scroll_y: f32,
    canvas: &Canvas,
) -> (usize, usize, usize, usize) {
    let preview_left = SIDEBAR_WIDTH + 16;
    let preview_top = HEADER_HEIGHT + 16;
    let preview_right = canvas.width().saturating_sub(16);
    let preview_bottom = canvas.height().saturating_sub(16);
    let left = preview_left;
    let top = preview_top + ((rect.y - scroll_y).round().max(0.0) as usize);
    let width = preview_right.saturating_sub(preview_left);
    let height = rect.height.round().max(1.0) as usize;
    (
        left.min(preview_right),
        top.min(preview_bottom),
        width.min(preview_right.saturating_sub(left)),
        height.min(preview_bottom.saturating_sub(top)),
    )
}

fn clipped_viewer_rect_block_row_preview_bounds(
    rect: ViewerRect,
    scroll_y: f32,
    canvas: &Canvas,
) -> (usize, usize, usize, usize) {
    let (left, top, width, _) = viewer_rect_block_row_preview_bounds(rect, scroll_y, canvas);
    let preview_bottom = canvas.height().saturating_sub(16);
    let clipped_top = (scroll_y - rect.y).max(0.0);
    let visible_height = (rect.height - clipped_top).round().max(1.0) as usize;
    (
        left,
        top,
        width,
        visible_height.min(preview_bottom.saturating_sub(top)),
    )
}

fn clipped_node_hit_block_row_preview_bounds(
    target: &UiTreeNodeHit,
    scroll_y: f32,
    canvas: &Canvas,
) -> (usize, usize, usize, usize) {
    let (left, top, width, _) = node_hit_block_row_preview_bounds(target, scroll_y, canvas);
    let preview_bottom = canvas.height().saturating_sub(16);
    let clipped_top = (scroll_y - target.rect.y as f32).max(0.0);
    let visible_height = (target.rect.height as f32 - clipped_top).round().max(1.0) as usize;
    (
        left,
        top,
        width,
        visible_height.min(preview_bottom.saturating_sub(top)),
    )
}

fn inside_preview(index: usize, width: usize) -> bool {
    let x = index % width;
    let y = index / width;
    x >= SIDEBAR_WIDTH + 16 && y >= HEADER_HEIGHT + 16
}

#[path = "frame_interaction_tests/controls_tests.rs"]
mod controls;

#[path = "frame_interaction_tests/hover_tests.rs"]
mod hover;

#[path = "frame_interaction_tests/fixtures_tests.rs"]
mod fixtures;

#[path = "frame_interaction_tests/hit_testing_tests.rs"]
mod hit_testing;

use hit_testing::{
    action_count, assert_host_action_hits_visible, diagram_host_action_hit,
    hovered_node_id_for_hit, hovered_target_node_hit, render_scroll_delta,
};

#[path = "frame_interaction_tests/pixels_tests.rs"]
mod pixels;

use pixels::{
    hit_scroll_y, preview_color_count, preview_color_count_in_rect, preview_diff_bounds,
    preview_diff_pixel_count, preview_hover_diff_by_expected_target_rect,
};
