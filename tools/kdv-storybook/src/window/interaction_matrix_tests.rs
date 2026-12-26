use crate::layout::{
    HEADER_HEIGHT, SIDEBAR_CONTENT_INSET, SIDEBAR_WIDTH, StorybookPreviewArea,
    preview_content_width, preview_viewport_height, sidebar_content_x,
};
use crate::mouse::mouse_test_support::{
    PointerHit, WINDOW_HEIGHT, WINDOW_WIDTH, pointer_for_accordion,
    pointer_for_internal_diagram_action, pointer_for_link, pointer_for_media_action,
    pointer_for_task,
};
use crate::mouse::{
    DocumentPoint, StorybookHostActionHits, StorybookHostActionRouter, StorybookMouse,
    StorybookMouseButton, StorybookPointer,
};
use crate::preview::PreviewScene;
use crate::preview_interaction_command_support::build_scene;
use crate::preview_theme_bridge::KucThemeBridge;
use crate::settings_action::StorybookSettingsField;
use katana_document_viewer::{
    DiagramViewportState, HostCommand, ViewerCommand, ViewerInteractionConfig, ViewerMode,
    ViewerTaskState, ViewerVector,
};
use katana_ui_core::molecule::SettingsListAction;
use katana_ui_core::render_model::{UiCursor, UiNode, UiNodeId, UiNodeKind, UiTextSpanAction};
use std::collections::BTreeMap;
use std::sync::OnceLock;

use super::interaction_matrix_support::{
    file_tree_item_point, first_directory_hit, settings_field_point, settings_field_target,
    settings_section_point, settings_section_target, storybook_with_catalog, storybook_with_label,
    storybook_with_minimal_catalog,
};

const SIDEBAR_TREE_HOVER_BACKGROUND: u32 = 0x243041;
const KUC_DARK_HOVER_BORDER: u32 = 0x569cd6;
static SAMPLE_BASIC_SCENE: OnceLock<Result<PreviewScene, String>> = OnceLock::new();
static SAMPLE_SCENE: OnceLock<Result<PreviewScene, String>> = OnceLock::new();
static DIRECT_HTML_ALIGNMENT_SCENE: OnceLock<Result<PreviewScene, String>> = OnceLock::new();
static SAMPLE_DIAGRAM_CONTROLS_SCENE: OnceLock<Result<PreviewScene, String>> = OnceLock::new();

fn sample_basic_scene() -> Result<PreviewScene, Box<dyn std::error::Error>> {
    cached_scene(
        &SAMPLE_BASIC_SCENE,
        "katana/sample_basic.md",
        ViewerInteractionConfig::default(),
    )
}

fn sample_scene() -> Result<PreviewScene, Box<dyn std::error::Error>> {
    cached_scene(
        &SAMPLE_SCENE,
        "katana/sample.md",
        ViewerInteractionConfig::default(),
    )
}

fn direct_html_alignment_scene() -> Result<PreviewScene, Box<dyn std::error::Error>> {
    cached_scene(
        &DIRECT_HTML_ALIGNMENT_SCENE,
        "direct/html-alignment.html",
        ViewerInteractionConfig::default(),
    )
}

fn sample_diagram_controls_scene() -> Result<PreviewScene, Box<dyn std::error::Error>> {
    cached_scene(
        &SAMPLE_DIAGRAM_CONTROLS_SCENE,
        "katana/sample_diagrams.md",
        ViewerInteractionConfig {
            diagram_controls_enabled: true,
            ..ViewerInteractionConfig::default()
        },
    )
}

fn cached_scene(
    cache: &'static OnceLock<Result<PreviewScene, String>>,
    path: &'static str,
    interaction: ViewerInteractionConfig,
) -> Result<PreviewScene, Box<dyn std::error::Error>> {
    cache
        .get_or_init(|| build_scene(path, interaction).map_err(|error| error.to_string()))
        .clone()
        .map_err(|error| std::io::Error::other(error).into())
}

#[test]
#[ignore = "covered by per-control window interaction gates; keep as manual aggregate audit"]
fn storybook_window_routes_visible_control_matrix() -> Result<(), Box<dyn std::error::Error>> {
    assert_tree_view_select_and_toggle()?;
    assert_settings_toggle_and_select()?;
    assert_document_link_task_and_accordion()?;
    assert_diagram_control_click_and_hover()?;
    Ok(())
}

#[path = "interaction_matrix_tests/section_checks.rs"]
mod section_checks;
#[path = "interaction_matrix_tests/section_headers.rs"]
mod section_headers;
#[path = "interaction_matrix_tests/toggle_centers.rs"]
mod toggle_centers;
#[path = "interaction_matrix_tests/toggle_edges.rs"]
mod toggle_edges;
use section_checks::{assert_section_header_edge_clicks, assert_section_header_toggles};
#[path = "interaction_matrix_tests/toggle_targets.rs"]
mod toggle_targets;
use toggle_targets::{
    HorizontalEdge, ToggleEdge, is_code_controls_enabled, is_diagram_controls_enabled,
    is_hover_highlight_enabled, is_image_controls_enabled, is_selection_enabled,
    section_header_edge_point, settings_toggle_edge_point,
};
#[path = "interaction_matrix_tests/control_routes.rs"]
mod control_routes;
#[path = "interaction_matrix_tests/typography_and_copy.rs"]
mod typography_and_copy;
use control_routes::{
    assert_document_link_task_and_accordion, assert_settings_toggle_and_select,
    assert_tree_view_select_and_toggle,
};
#[path = "interaction_matrix_tests/diagram_routes.rs"]
mod diagram_routes;
#[path = "interaction_matrix_tests/html_link.rs"]
mod html_link;
use diagram_routes::{assert_diagram_control_click_and_hover, find_node_by_id};
#[path = "interaction_matrix_tests/content_hover.rs"]
mod content_hover;
#[path = "interaction_matrix_tests/diagram_controls.rs"]
mod diagram_controls;
#[path = "interaction_matrix_tests/diagram_drag.rs"]
mod diagram_drag;
#[path = "interaction_matrix_tests/diagram_sequence.rs"]
mod diagram_sequence;
#[path = "interaction_matrix_tests/footnote_checks.rs"]
mod footnote_checks;
#[path = "interaction_matrix_tests/footnotes.rs"]
mod footnotes;
#[path = "interaction_matrix_tests/fullscreen_hits.rs"]
mod fullscreen_hits;
#[path = "interaction_matrix_tests/fullscreen_viewport.rs"]
mod fullscreen_viewport;
#[path = "interaction_matrix_tests/paragraph_link.rs"]
mod paragraph_link;
use footnote_checks::assert_sample_footnote_click;
#[path = "interaction_matrix_tests/link_target.rs"]
mod link_target;
#[path = "interaction_matrix_tests/list_link.rs"]
mod list_link;
use link_target::paragraph_link_pointer;
#[path = "interaction_matrix_tests/accordion.rs"]
mod accordion;
#[path = "interaction_matrix_tests/hover_pixels.rs"]
mod hover_pixels;
#[path = "interaction_matrix_tests/task_state.rs"]
mod task_state;
use hover_pixels::{
    assert_hover_surface_increased, color_count, non_color_count_in_radius,
    pointer_for_plain_block, theme_color,
};
#[path = "interaction_matrix_tests/task_queries.rs"]
mod task_queries;
use task_queries::{node_value_for_state, only_task_override, task_state_values};
#[path = "interaction_matrix_tests/diagram_surface.rs"]
mod diagram_surface;
use diagram_surface::{
    only_diagram_viewport, pointer_for_first_diagram_body, pointer_for_first_visible_diagram_body,
    reset_only_diagram_viewport_for_fullscreen_overlay,
};
#[path = "interaction_matrix_tests/diagram_dispatch.rs"]
mod diagram_dispatch;
use diagram_dispatch::{
    assert_diagram_fullscreen_overlay_dispatch, assert_diagram_window_dispatch,
    click_diagram_control_from_current_scene, diagram_control_actions,
    fullscreen_diagram_overlay_actions,
};
#[path = "interaction_matrix_tests/element_queries.rs"]
mod element_queries;
use element_queries::{
    accordion_open_state, first_accordion_node_id, first_accordion_override_key,
    image_surface_debug_values, max_image_surface_display_width_milli,
    media_host_action_debug_values, visible_fullscreen_pixels,
};
#[path = "interaction_matrix_tests/fullscreen_hits_support.rs"]
mod fullscreen_hits_support;
use fullscreen_hits_support::{
    assert_fullscreen_backdrop_hit_uses_katana_contract,
    assert_fullscreen_close_hit_uses_katana_contract,
    assert_fullscreen_close_hit_uses_katana_contract_for_size,
    fullscreen_canvas_point_for_document_point, pointer_for_fullscreen_close_in_viewport,
    pointer_for_internal_diagram_action_in_viewport,
};
#[path = "interaction_matrix_tests/pixel_diff.rs"]
mod pixel_diff;
use pixel_diff::{pixel_diff_count, pixel_diff_count_in_radius, pixel_diff_count_in_rect};
