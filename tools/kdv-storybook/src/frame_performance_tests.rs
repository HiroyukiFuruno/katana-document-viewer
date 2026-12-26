use super::{FrameRenderRequest, StorybookFrameRenderer};
use crate::args::StorybookArgs;
use crate::catalog::{FixtureCatalog, StorybookFixture};
use crate::preview::PreviewBuilder;
use crate::preview_build_request::{PreviewBuildAssetMode, PreviewBuildRequest};
use crate::preview_build_support::PreviewBuildSupport;
use crate::window::StorybookWindow;
use katana_document_viewer::{
    ViewerInteractionConfig, ViewerMode, ViewerSearchState, ViewerTarget, ViewerViewport,
};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const FRAME_WIDTH: usize = 1280;
const FRAME_HEIGHT: usize = 720;
const LARGE_FRAME_WIDTH: usize = 2048;
const LARGE_FRAME_HEIGHT: usize = 1496;
const PREVIEW_WIDTH: f32 = 900.0;
const PREVIEW_HEIGHT: f32 = 600.0;
const STORYBOOK_SWITCH_BUDGET: Duration = Duration::from_millis(600);
const SCROLL_FRAME_COUNT: usize = 12;
const STORYBOOK_SCROLL_BUDGET: Duration = Duration::from_millis(600);
const DEEP_SCROLL_FRAME_COUNT: usize = 6;
const DEEP_SCROLL_BUDGET: Duration = Duration::from_millis(600);
const WINDOW_SCROLL_FRAME_COUNT: usize = 8;
const WINDOW_SCROLL_BUDGET: Duration = Duration::from_millis(130);
const WINDOW_SCROLL_HOVER_BUDGET: Duration = Duration::from_millis(180);
const WINDOW_HOVER_RESOLUTION_BUDGET: Duration = Duration::from_millis(180);
const SCROLL_PERFORMANCE_ARTIFACT_ENV: &str = "KDV_STORYBOOK_SCROLL_PERFORMANCE_ARTIFACT";
const DEFAULT_SCROLL_PERFORMANCE_ARTIFACT: &str =
    "target/acceptance/kdv-storybook-scroll-performance.txt";
const SCROLL_PERFORMANCE_MAX_FULL_REDRAW_FALLBACKS: usize = 0;
const SCROLL_PERFORMANCE_DIAGRAM_FIXTURE: &str = "katana/sample_drawio_performance.md";

struct ScrollPerformanceSample {
    fixture_label: String,
    elapsed: Duration,
    frame_times: Vec<Duration>,
    render_times: Vec<Duration>,
    present_times: Vec<Duration>,
    apply_times: Vec<Duration>,
    ensure_times: Vec<Duration>,
    redraw_times: Vec<Duration>,
    update_times: Vec<Duration>,
    asset_times: Vec<Duration>,
    full_preview_redraw_fallback_count: usize,
}

fn render_sidebar_for_scroll(
    fixture: &StorybookFixture,
    scene: &crate::preview::PreviewScene,
) -> crate::canvas::Canvas {
    let interaction = ViewerInteractionConfig::default();
    let request = FrameRenderRequest {
        width: FRAME_WIDTH,
        height: FRAME_HEIGHT,
        fixtures: std::slice::from_ref(fixture),
        selected_index: 0,
        scene: Some(scene),
        scroll_y: 0.0,
        sidebar_scroll: Default::default(),
        file_tree_state: Default::default(),
        settings_state: &Default::default(),
        dark: true,
        interaction: &interaction,
        typography: Default::default(),
        last_command_label: "none",
        task_context_menu: None,
        hovered_node_id: None,
        hovered_action_node_id: None,
        animation_phase: 0,
    };
    StorybookFrameRenderer::render_sidebar(&request)
}

fn render_scroll_frame_with_sidebar(
    fixture: &StorybookFixture,
    scene: &crate::preview::PreviewScene,
    scroll_y: f32,
    sidebar: &crate::canvas::Canvas,
) {
    let interaction = ViewerInteractionConfig::default();
    let request = FrameRenderRequest {
        width: FRAME_WIDTH,
        height: FRAME_HEIGHT,
        fixtures: std::slice::from_ref(fixture),
        selected_index: 0,
        scene: Some(scene),
        scroll_y,
        sidebar_scroll: Default::default(),
        file_tree_state: Default::default(),
        settings_state: &Default::default(),
        dark: true,
        interaction: &interaction,
        typography: Default::default(),
        last_command_label: "none",
        task_context_menu: None,
        hovered_node_id: None,
        hovered_action_node_id: None,
        animation_phase: 0,
    };
    let _canvas = StorybookFrameRenderer::render_with_sidebar(request, sidebar);
}

fn fixture_path(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../assets/fixtures/{path}"))
}

fn visible_target_summary(targets: &[ViewerTarget], scroll_y: f32, height: f32) -> String {
    let bottom = scroll_y + height;
    targets
        .iter()
        .filter(|target| target.rect.y < bottom && target.rect.y + target.rect.height > scroll_y)
        .take(6)
        .map(|target| {
            let label = target
                .source
                .raw
                .text
                .lines()
                .next()
                .unwrap_or("")
                .chars()
                .take(32)
                .collect::<String>();
            format!("{}@{:.0}+{:.0}", label, target.rect.y, target.rect.height)
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

#[path = "frame_performance_tests/fixture_switch_tests.rs"]
mod fixture_switch;

#[path = "frame_performance_tests/document_scroll_tests.rs"]
mod document_scroll;

#[path = "frame_performance_tests/window_scroll_tests.rs"]
mod window_scroll;

#[path = "frame_performance_tests/scaled_scroll_tests.rs"]
mod scaled_scroll;

#[path = "frame_performance_tests/large_window_tests.rs"]
mod large_window;

use large_window::{
    assert_large_window_loaded_diagram_scroll_performance,
    large_window_loaded_diagram_wheel_performance_sample,
};

#[path = "frame_performance_tests/measurement_tests.rs"]
mod measurement;

use measurement::write_scroll_performance_artifact;

#[path = "frame_performance_tests/wheel_tests.rs"]
mod wheel;

#[path = "frame_performance_tests/hover_tests.rs"]
mod hover;
