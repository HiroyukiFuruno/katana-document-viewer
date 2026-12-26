use super::{FrameRenderRequest, StorybookFrameRenderer};
use crate::canvas::Canvas;
use crate::catalog::StorybookFixture;
use crate::frame_preview_pixels::FramePreviewPixels;
use crate::frame_role_pixel_case::{FixtureRolePixelCase, RolePixelExpectation};
use crate::layout::StorybookPreviewArea;
use crate::mouse::StorybookHostActionHits;
use crate::preview::{PreviewBuilder, PreviewScene};
use crate::preview_theme_bridge::KucThemeBridge;
use katana_document_viewer::KdvThemeSnapshot;
use katana_document_viewer::{
    ViewerInteractionConfig, ViewerMediaControlAction, ViewerMediaControlKind, ViewerViewport,
};
use katana_ui_core::render_model::UiNode;
use katana_ui_core_storybook::{UiTreeRenderArea, UiTreeStorybookHost};
use std::path::PathBuf;

const FRAME_WIDTH: usize = 1280;
const FRAME_HEIGHT: usize = 12000;
const PREVIEW_WIDTH: f32 = 900.0;
const PREVIEW_HEIGHT: f32 = 11800.0;
const KUC_DARK_SELECTION: u32 = 0x264f78;
const ANY_PREVIEW_CONTENT: u32 = u32::MAX;

fn fixture_cases(
    code_background_color: u32,
    table_row_color: u32,
    alert_warning_color: u32,
    quote_background_color: u32,
    footnote_background_color: u32,
) -> Vec<FixtureRolePixelCase> {
    vec![
        FixtureRolePixelCase {
            fixture: "katana/sample_basic.md",
            roles: vec![
                RolePixelExpectation::new("heading", KUC_DARK_SELECTION, 1, 512),
                RolePixelExpectation::new("code", code_background_color, 1, 512),
                RolePixelExpectation::new("table", table_row_color, 1, 512),
                RolePixelExpectation::new("alert", alert_warning_color, 1, 16),
                RolePixelExpectation::new("blockquote", quote_background_color, 1, 128),
                RolePixelExpectation::new("footnote", footnote_background_color, 1, 128),
                RolePixelExpectation::new("list-marker", KUC_DARK_SELECTION, 1, 512),
            ],
        },
        FixtureRolePixelCase {
            fixture: "direct/html-alignment.html",
            roles: vec![
                RolePixelExpectation::new("html-centered-preview", ANY_PREVIEW_CONTENT, 1, 128),
                RolePixelExpectation::new("html-right-preview", ANY_PREVIEW_CONTENT, 1, 128),
                RolePixelExpectation::new("html-left-preview", ANY_PREVIEW_CONTENT, 1, 128),
                RolePixelExpectation::new("table", table_row_color, 1, 128),
            ],
        },
    ]
}

fn count_role(node: &UiNode, role: &str) -> usize {
    usize::from(node.props().text.role == role)
        + node
            .children()
            .iter()
            .map(|child| count_role(child, role))
            .sum::<usize>()
}

fn count_color(canvas: &Canvas, color: u32) -> usize {
    FramePreviewPixels::count_color(canvas, color)
}

fn count_color_in_rect(
    canvas: &Canvas,
    color: u32,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
) -> usize {
    let x_end = x.saturating_add(width).min(canvas.width());
    let y_end = y.saturating_add(height).min(canvas.height());
    let mut count = 0;
    for row in y..y_end {
        count += (x..x_end)
            .filter(|column| canvas.pixels()[row * canvas.width() + *column] == color)
            .count();
    }
    count
}

fn count_pixels(canvas: &Canvas, color: u32) -> usize {
    if color == ANY_PREVIEW_CONTENT {
        return FramePreviewPixels::count_non_background(canvas, true);
    }
    count_color(canvas, color)
}

fn has_syntax_pixel(node: &UiNode, canvas: &Canvas) -> bool {
    node.props().text.spans.iter().any(|span| {
        let color = span.style.color_rgba;
        color[3] > 0 && span.style.monospace && count_color(canvas, rgba_to_rgb(color)) > 0
    }) || node
        .children()
        .iter()
        .any(|child| has_syntax_pixel(child, canvas))
}

fn rgba_to_rgb(value: [u8; 4]) -> u32 {
    (u32::from(value[0]) << 16) | (u32::from(value[1]) << 8) | u32::from(value[2])
}

fn fixture(path: &str) -> StorybookFixture {
    StorybookFixture {
        label: path.to_string(),
        path: PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../assets/fixtures/{path}")),
    }
}

fn code_copy_action_id() -> String {
    ViewerMediaControlAction::host_action_id_for(ViewerMediaControlKind::Code, "copy-code")
}

struct RenderedFixture {
    canvas: Canvas,
    scene: PreviewScene,
}

#[path = "frame_role_pixel_tests/role_colors_tests.rs"]
mod role_colors;

#[path = "frame_role_pixel_tests/alerts_tests.rs"]
mod alerts;

use alerts::{
    assert_alert_color_reaches_frame, assert_alert_token_reaches_scene, collect_alert_nodes,
    dark_theme_rgb, render_single_alert,
};

#[path = "frame_role_pixel_tests/render_tests.rs"]
mod render;

use render::{render_fixture, render_scene_with_scroll};
