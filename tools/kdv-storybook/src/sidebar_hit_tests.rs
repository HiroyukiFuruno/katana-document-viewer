use super::{SidebarHit, SidebarHitRequest, SidebarHitResult};
use crate::canvas::{Canvas, SurfaceArea};
use crate::catalog::StorybookFixture;
use crate::frame_ui_surface::render_ui_tree_for_theme_flag;
use crate::layout::{
    SIDEBAR_CONTENT_INSET, SIDEBAR_WIDTH, sidebar_content_height, sidebar_content_width,
    sidebar_content_x,
};
use crate::sidebar::{StorybookSidebar, StorybookSidebarRequest, StorybookSidebarScroll};
use crate::sidebar_test_support::{
    StorybookFileTreeItemPointRequest, StorybookSettingsFieldHitRequest,
    StorybookSettingsHitTarget, StorybookSettingsSectionHitRequest,
};
use katana_document_viewer::{ViewerInteractionConfig, ViewerTypographyConfig};
use katana_ui_core::molecule::{
    FileTree, FileTreeAction, FileTreeState, SettingsListAction, SettingsValue,
};
use katana_ui_core::render_model::UiHostActionPlan;
use katana_ui_core::theme::ThemeSnapshot;
use katana_ui_core_storybook::UiTreeStorybookHost;
use std::collections::HashSet;
use std::path::PathBuf;

const DARK_ACCENT: u32 = 0x569cd6;
const DARK_SELECTION: u32 = 0x264f78;
const MIN_TOGGLE_TRACK_PIXELS_PER_ROW: usize = 20;
const MIN_FILE_ROW_SELECTION_PIXELS_PER_ROW: usize = 80;

fn file_tree_item_canvas_point(
    fixtures: &[StorybookFixture],
    interaction: &ViewerInteractionConfig,
    item_id: &str,
    height: usize,
) -> (f32, f32) {
    file_tree_item_canvas_point_with_scroll(
        fixtures,
        interaction,
        item_id,
        StorybookSidebarScroll::default(),
        height,
    )
}

fn file_tree_item_canvas_point_with_scroll(
    fixtures: &[StorybookFixture],
    interaction: &ViewerInteractionConfig,
    item_id: &str,
    scroll: StorybookSidebarScroll,
    height: usize,
) -> (f32, f32) {
    let _ = interaction;
    let Some(point) =
        StorybookSidebar::fixture_canvas_point_for_item_id(StorybookFileTreeItemPointRequest {
            fixtures,
            selected_index: 0,
            state: &FileTreeState::default(),
            item_id,
            height: sidebar_content_height(height),
            scroll,
        })
    else {
        return missing_canvas_point(format!("file tree target missing: {item_id}"));
    };
    (point.x, point.y)
}

fn target_canvas_x(target: &StorybookSettingsHitTarget) -> f32 {
    target.canvas_point().x
}

fn target_canvas_y(target: &StorybookSettingsHitTarget) -> f32 {
    target.canvas_point().y
}

fn fixtures() -> Vec<StorybookFixture> {
    vec![
        fixture("direct/sample.md"),
        fixture("katana/html-alignment.htm"),
    ]
}

fn request<'a>(
    fixtures: &'a [StorybookFixture],
    interaction: &'a ViewerInteractionConfig,
    selected_index: usize,
    height: usize,
) -> SidebarHitRequest<'a> {
    request_with_scroll(
        fixtures,
        interaction,
        selected_index,
        StorybookSidebarScroll::default(),
        height,
    )
}

fn request_with_scroll<'a>(
    fixtures: &'a [StorybookFixture],
    interaction: &'a ViewerInteractionConfig,
    selected_index: usize,
    scroll: StorybookSidebarScroll,
    height: usize,
) -> SidebarHitRequest<'a> {
    SidebarHitRequest {
        fixtures,
        selected_index,
        scene: None,
        dark: true,
        interaction,
        typography: Default::default(),
        settings_state: Default::default(),
        file_tree_state: Default::default(),
        scroll,
        width: 1000,
        height,
    }
}

fn fixture(label: &str) -> StorybookFixture {
    StorybookFixture {
        label: label.to_string(),
        path: PathBuf::from(label),
    }
}

#[path = "sidebar_hit_tests/files_tests.rs"]
mod files;

#[path = "sidebar_hit_tests/file_edges_tests.rs"]
mod file_edges;

#[path = "sidebar_hit_tests/toggles_tests.rs"]
mod toggles;

#[path = "sidebar_hit_tests/settings_tests.rs"]
mod settings;

#[path = "sidebar_hit_tests/render_tests.rs"]
mod render;

use render::{
    rendered_host_action_canvas_point, rendered_sidebar_canvas, rendered_toggle_track_canvas_point,
    rendered_toggle_track_canvas_point_at_scale,
};

#[path = "sidebar_hit_tests/pixel_targets_tests.rs"]
mod pixel_targets;

use pixel_targets::{
    rendered_file_row_canvas_point_at_scale, rendered_settings_host_action_canvas_point,
    rendered_toggle_track_center,
};

#[path = "sidebar_hit_tests/field_targets_tests.rs"]
mod field_targets;

use field_targets::{
    missing_canvas_point, settings_field_hit_at, settings_field_target_option,
    settings_section_target, settings_update_field_at, settings_update_target,
};
