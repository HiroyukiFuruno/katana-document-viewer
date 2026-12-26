use super::types::{ViewerHtmlRole, ViewerNodeKind, ViewerNodePlanMetrics};
use crate::viewer::code_block_metrics::ViewerCodeBlockMetrics;
use crate::viewer::settings_update::ViewerTypographyConfig;

const BASE_BODY_FONT_SIZE: f32 = 24.0;
const HEADING_1_BLOCK_HEIGHT: f32 = 92.0;
const HEADING_2_BLOCK_HEIGHT: f32 = 78.0;
const HEADING_DEFAULT_BLOCK_HEIGHT: f32 = 66.0;
const DIAGRAM_BLOCK_HEIGHT: f32 = 180.0;
const MEDIA_BLOCK_HEIGHT: f32 = 160.0;
const BADGE_ROW_BLOCK_HEIGHT: f32 = 46.0;
const SURFACE_CONTENT_WIDTH: usize = 1168;
const RULE_BLOCK_HEIGHT: f32 = 34.0;
const BODY_BLOCK_HEIGHT: f32 = 46.0;
const BODY_LINE_HEIGHT: f32 = 46.0;
const ALERT_VERTICAL_PADDING: f32 = 32.0;
const COMPACT_BODY_FONT_SIZE: f32 = 14.0;
const COMPACT_HEADING_1_BLOCK_HEIGHT: f32 = 43.0;
const COMPACT_HEADING_2_BLOCK_HEIGHT: f32 = 34.0;
const COMPACT_HEADING_DEFAULT_BLOCK_HEIGHT: f32 = 30.0;
const COMPACT_LONG_HEADING_2_EXTRA_HEIGHT: f32 = 13.0;
const LONG_HEADING_2_MIN_CHARS: usize = 64;
const COMPACT_BODY_BLOCK_HEIGHT: f32 = 20.0;
const COMPACT_BODY_LINE_HEIGHT: f32 = 23.0;
const BODY_MAX_CHARS: usize = 58;
const TEXT_BLOCK_PADDING: f32 = 0.0;

pub(super) struct ViewerNodeMetrics;

#[cfg(test)]
#[path = "metrics_block_metrics_tests.rs"]
mod block_metrics_tests;
#[path = "metrics_core.rs"]
mod core;
#[cfg(test)]
#[path = "metrics_heading_metrics_tests.rs"]
mod heading_metrics_tests;
#[path = "metrics_table.rs"]
mod table;
#[path = "metrics_text.rs"]
mod text;
