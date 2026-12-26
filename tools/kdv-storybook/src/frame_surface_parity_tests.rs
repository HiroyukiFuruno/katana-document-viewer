use super::frame_surface_dump::{SurfaceDump, SurfaceDumpImage};
use super::frame_surface_similarity::SurfaceParityScorer;
use super::{FrameRenderRequest, StorybookFrameRenderer};
use crate::canvas::Canvas;
use crate::catalog::StorybookFixture;
use crate::layout::{HEADER_HEIGHT, SIDEBAR_WIDTH, preview_content_width};
use crate::preview::PreviewBuilder;
use crate::preview_build_request::{PreviewBuildAssetMode, PreviewBuildRequest};
use katana_document_viewer::{
    ViewerInteractionConfig, ViewerMode, ViewerSearchState, ViewerTarget, ViewerViewport,
};
use katana_ui_core::render_model::{UiDimension, UiNode, UiNodeKind, UiVisualRole};
use std::collections::BTreeMap;
use std::path::PathBuf;

const SURFACE_WIDTH: usize = 1280;
const FRAME_WIDTH: usize = SIDEBAR_WIDTH + SURFACE_WIDTH * 2 + 32;
const FRAME_MIN_HEIGHT: usize = 12000;
const PREVIEW_HEIGHT: f32 = 11800.0;
const MINIMUM_SURFACE_SCORE: u8 = 95;
const RGBA_CHANNELS: usize = 4;
const VIEWER_SURFACE_PADDING_TOP: usize = 16;
const EXPORT_MEDIA_VERTICAL_MARGIN_PX: i32 = 18;
const KATANA_VIEWER_SURFACE_PARITY_FAST_FIXTURES: &[&str] = &[
    "direct/html-alignment.htm",
    "direct/html-alignment.html",
    "direct/kdv-icon.png",
    "direct/kdv-icon.svg",
    "katana/sample_html.md",
];

const KATANA_VIEWER_SURFACE_PARITY_DIAGRAM_FIXTURES: &[&str] = &[
    "direct/sample.md",
    "direct/sample.drawio",
    "direct/sample.drowio",
    "direct/sample.mermaid",
    "direct/sample.mmd",
    "direct/sample.plantuml",
    "direct/sample.puml",
    "katana/sample.md",
    "katana/sample_basic.md",
    "katana/sample_diagrams.md",
];

const DIAGRAM_FIXTURE_EXTENSIONS: &[&str] = &[
    ".drawio",
    ".drowio",
    ".mermaid",
    ".mmd",
    ".plantuml",
    ".puml",
];

fn is_diagram_heavy_fixture(fixture: &str) -> bool {
    DIAGRAM_FIXTURE_EXTENSIONS
        .iter()
        .any(|extension| fixture.ends_with(extension))
        || matches!(
            fixture,
            "direct/sample.md"
                | "katana/sample.md"
                | "katana/sample_basic.md"
                | "katana/sample_diagrams.md"
        )
}

struct SurfaceParitySupport;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ContentBounds {
    min_x: usize,
    min_y: usize,
    max_x: usize,
    max_y: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ContentSample {
    x: usize,
    y: usize,
    rgb: [u8; 3],
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TargetSample {
    node_id: String,
    artifact_id: String,
    y: i32,
    height: i32,
    line: usize,
    raw: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct UiNodeSample {
    id: String,
    kind: String,
    label: String,
    role: String,
    height: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RowLossTargetSample {
    start: usize,
    end: usize,
    loss: usize,
    target: Option<TargetSample>,
}

impl ContentBounds {
    fn empty() -> Self {
        Self {
            min_x: usize::MAX,
            min_y: usize::MAX,
            max_x: 0,
            max_y: 0,
        }
    }

    fn include(&mut self, x: usize, y: usize) {
        self.min_x = self.min_x.min(x);
        self.min_y = self.min_y.min(y);
        self.max_x = self.max_x.max(x);
        self.max_y = self.max_y.max(y);
    }

    fn into_option(self) -> Option<Self> {
        if self.min_x == usize::MAX {
            None
        } else {
            Some(self)
        }
    }
}

struct RenderedSurfaceFixture {
    canvas: Canvas,
    scene: crate::preview::PreviewScene,
}

#[path = "frame_surface_parity_tests/sample_tests.rs"]
mod sample;

#[path = "frame_surface_parity_tests/html_tests.rs"]
mod html;

#[path = "frame_surface_parity_tests/compare_tests.rs"]
mod compare;

#[path = "frame_surface_parity_tests/render_tests.rs"]
mod render;

#[path = "frame_surface_parity_tests/geometry_tests.rs"]
mod geometry;

#[path = "frame_surface_parity_tests/planning_tests.rs"]
mod planning;

#[path = "frame_surface_parity_tests/bounds_tests.rs"]
mod bounds;

#[path = "frame_surface_parity_tests/targets_tests.rs"]
mod targets;

#[test]
#[ignore = "score gate runs exact surface parity fixtures explicitly"]
fn storybook_frame_matches_export_surface_for_katana_viewer()
-> Result<(), Box<dyn std::error::Error>> {
    SurfaceParitySupport::assert_fixtures(KATANA_VIEWER_SURFACE_PARITY_FAST_FIXTURES)
}

#[test]
#[ignore = "score gate runs exact diagram-heavy surface parity fixtures explicitly"]
fn storybook_frame_matches_export_surface_for_katana_viewer_diagrams()
-> Result<(), Box<dyn std::error::Error>> {
    SurfaceParitySupport::assert_fixtures(KATANA_VIEWER_SURFACE_PARITY_DIAGRAM_FIXTURES)
}
