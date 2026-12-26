use super::metrics::ViewerNodeMetrics;
use super::planned_node::PlannedNode;
use super::types::{ViewerHtmlRole, ViewerNodeKind, ViewerNodePlanMetrics};
use crate::Artifact;
use crate::forge::BuildGraph;
use crate::preview_surface::{
    KDV_INTERACTIVE_PREVIEW_SURFACE_HORIZONTAL_PADDING_PX, KDV_VIEWER_SURFACE_PADDING_PX,
};
use crate::viewer::settings_update::ViewerTypographyConfig;
use katana_markdown_model::KmmNode;

const SURFACE_CONTENT_WIDTH: u32 = 1168;
const DIAGRAM_MAX_WIDTH: u32 = 860;
const MATH_MAX_WIDTH: u32 = 760;
const MEDIA_VERTICAL_MARGIN: f32 = 34.0;
const DIAGRAM_FALLBACK_HEIGHT: f32 = 156.0;
const MATH_FALLBACK_HEIGHT: f32 = 74.0;

#[derive(Clone, Copy)]
struct MediaHeightContext<'a> {
    graph: Option<&'a BuildGraph>,
    artifacts: &'a [Artifact],
    node: &'a KmmNode,
    planned: &'a PlannedNode,
    typography: ViewerTypographyConfig,
    content_width: u32,
    viewport_width: u32,
    height_mode: ViewerHeightMode,
    metrics: Option<&'a ViewerNodePlanMetrics>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ViewerHeightMode {
    InteractivePreview,
    ExportSurface,
}

#[derive(Clone, Copy)]
pub(super) struct ViewerHeightProfile<'a> {
    pub(super) mode: ViewerHeightMode,
    pub(super) metrics: Option<&'a ViewerNodePlanMetrics>,
}

pub(super) struct ViewerMediaHeight;

#[path = "builder_media_asset_height.rs"]
mod asset_height;
#[path = "builder_media_data_image.rs"]
mod data_image;
#[cfg(test)]
#[path = "builder_media_test_fixtures.rs"]
mod fixtures;
#[path = "builder_media_height_flow.rs"]
mod flow;
#[path = "builder_media_height_measure.rs"]
mod measure;
#[path = "builder_span_line_counter.rs"]
mod span_line_counter;
#[path = "builder_media_surface_height.rs"]
mod surface_height;
#[cfg(test)]
#[path = "builder_media_height_tests.rs"]
mod tests;
#[path = "builder_media_text_height.rs"]
mod text_height;
