use crate::document_viewer::asset_index::KucArtifactIndex;
use crate::document_viewer::media_control_icons::KucMediaControlIconSet;
use crate::document_viewer::node_labels::{CODE_FONT_ROLE, KucNodeLabels};
use crate::preview_theme_bridge::KucThemeBridge;
use katana_document_viewer::{
    DiagramViewportState, ViewerHtmlRole, ViewerInteractionConfig, ViewerNode, ViewerNodeKind,
    ViewerNodePlanMetrics, ViewerTableProjection, ViewerTableRowMetrics, ViewerTaskState,
    ViewerTypographyConfig,
};
use katana_ui_core::atom::{Divider, Text};
use katana_ui_core::layout::{Alignment, Row, Stack};
use katana_ui_core::render_model::{
    UiBorder, UiDimension, UiEdgeInsets, UiNode, UiNodeKind, UiPosition, UiVisualRole,
};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

const KATANA_MEDIA_ROW_IMAGE_TOP_INSET_PX: u16 = 0;
const KATANA_HTML_TOP_ADJUSTMENT_PX: u16 = 7;
// KDV planner と同じ行高を使い、リンク行の後続位置を揃える。
const KATANA_HTML_PARENT_ROW_EXTRA_PX: f32 = 1.0;
const RGBA_CHANNEL_COUNT: usize = 4;
type RgbaChannels = [u8; RGBA_CHANNEL_COUNT];

pub(crate) struct KucNodeFactory<'a> {
    artifacts: KucArtifactIndex<'a>,
    content_width: u32,
    max_media_width: u32,
    interaction: ViewerInteractionConfig,
    diagram_viewports: Option<&'a BTreeMap<String, DiagramViewportState>>,
    image_viewports: Option<&'a BTreeMap<String, DiagramViewportState>>,
    task_state_overrides: Option<&'a BTreeMap<String, ViewerTaskState>>,
    hovered_node_id: Option<&'a str>,
    accordion_open_overrides: Option<&'a BTreeMap<String, bool>>,
    copied_code_node_ids: Option<&'a BTreeSet<String>>,
    media_control_icons: KucMediaControlIconSet,
    typography: ViewerTypographyConfig,
    viewer_node_plan_metrics: Option<ViewerNodePlanMetrics>,
    body_line_height: f32,
    list_host: Option<&'a katana_ui_core_storybook::UiTreeSurfaceHost>,
    plain_fit_by_id: RefCell<BTreeMap<String, bool>>,
    measurement_error: RefCell<Option<String>>,
    export_surface: bool,
    viewer_background: Option<RgbaChannels>,
    table_backgrounds: [Option<String>; 2],
    fullscreen_viewport_width: Option<u32>,
    fullscreen_viewport_height: Option<u32>,
    table_projections: BTreeMap<String, ViewerTableProjection>,
    table_row_metrics: BTreeMap<String, ViewerTableRowMetrics>,
}

#[path = "node_factory_config.rs"]
mod config;
#[path = "node_factory_geometry.rs"]
mod geometry;
#[path = "node_factory_layout.rs"]
mod layout;
#[path = "node_factory_render.rs"]
mod render;

#[path = "node_factory_accordion.rs"]
mod accordion;
#[path = "node_factory_alert.rs"]
mod alert;
#[path = "node_factory_blockquote.rs"]
mod blockquote;
#[path = "node_factory_code.rs"]
mod code;
#[path = "node_factory_footnote.rs"]
mod footnote;
#[path = "node_factory_hover.rs"]
mod hover;
#[path = "node_factory_html_badge.rs"]
mod html_badge;
#[path = "node_factory_html_badge_parser.rs"]
mod html_badge_parser;
#[path = "node_factory_html_image.rs"]
mod html_image;
#[path = "node_factory_list_height.rs"]
mod list_height;
#[path = "node_factory_list_impl.rs"]
mod list_impl;
#[path = "node_factory_media_controls.rs"]
mod media_controls;
#[path = "node_factory_media_diagram_controls.rs"]
mod media_diagram_controls;
#[path = "node_factory_media_geometry.rs"]
mod media_geometry;
#[path = "node_factory_media_image_controls.rs"]
mod media_image_controls;
#[path = "node_factory_media_impl.rs"]
mod media_impl;
#[path = "node_factory_metrics.rs"]
mod metrics;
#[path = "node_factory_table.rs"]
mod table;
#[path = "node_factory_task_state.rs"]
mod task_state;
#[path = "node_factory_text.rs"]
mod text;

#[cfg(test)]
#[path = "node_factory_test_modules.rs"]
mod test_modules;
