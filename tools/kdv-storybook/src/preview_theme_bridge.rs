use katana_document_viewer::ViewerNodePlanMetrics;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

const KATANA_HEADING_1_SIZE_RATIO: f32 = 1.5;
const KATANA_HEADING_2_PROGRESS: f32 = 0.835;
const KATANA_HEADING_3_PROGRESS: f32 = 0.668;
const KATANA_HEADING_4_PROGRESS: f32 = 0.501;
const KATANA_HEADING_5_PROGRESS: f32 = 0.334;
const KATANA_HEADING_6_PROGRESS: f32 = 0.167;
// KatanA's CommonMark renderer uses this logical item spacing between widgets.
// It is independent of the surface scale factor, which is applied by the
// render surface rather than the viewer node plan.
const KATANA_MARKDOWN_ITEM_SPACING_Y: f32 = 4.0;

pub(crate) struct KucThemeBridge;

#[derive(Clone)]
struct MeasuredViewerTypography {
    plan: ViewerNodePlanMetrics,
    body_baseline: f32,
    heading_baselines: [f32; 6],
}

type ViewerMetricsCache = Mutex<HashMap<u16, MeasuredViewerTypography>>;

static VIEWER_METRICS_CACHE: OnceLock<ViewerMetricsCache> = OnceLock::new();

#[path = "preview_theme_bridge_colors.rs"]
mod colors;
#[path = "preview_theme_bridge_fonts.rs"]
mod fonts;
#[path = "preview_measurement_hosts.rs"]
mod measurement_hosts;
pub(crate) use measurement_hosts::MeasurementHosts;
#[path = "preview_theme_bridge_metrics.rs"]
mod metrics;
#[cfg(test)]
#[path = "preview_theme_bridge_tests.rs"]
mod tests;
#[path = "preview_theme_bridge_typography.rs"]
mod typography;
