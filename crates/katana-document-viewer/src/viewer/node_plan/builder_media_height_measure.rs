use super::{
    Artifact, KDV_INTERACTIVE_PREVIEW_SURFACE_HORIZONTAL_PADDING_PX, KDV_VIEWER_SURFACE_PADDING_PX,
    MediaHeightContext, PlannedNode, ViewerHeightMode, ViewerMediaHeight, ViewerNodeMetrics,
    ViewerNodePlanMetrics, ViewerTypographyConfig,
};

impl ViewerMediaHeight {
    pub(super) fn diagram_or_fallback_height(
        artifacts: &[Artifact],
        planned: &PlannedNode,
        kind: crate::viewer::node_plan::types::ViewerDiagramKind,
        fallback_height: f32,
        content_width: u32,
        height_mode: ViewerHeightMode,
    ) -> f32 {
        Self::diagram_height(artifacts, planned, kind, content_width, height_mode)
            .unwrap_or(fallback_height)
    }

    pub(super) fn image_or_text_height(
        artifacts: &[Artifact],
        planned: &PlannedNode,
        typography: ViewerTypographyConfig,
    ) -> f32 {
        Self::image_height(artifacts, planned).unwrap_or_else(|| {
            ViewerNodeMetrics::block_height(&planned.kind, &planned.text, typography)
        })
    }

    pub(super) fn table_height(
        planned: &PlannedNode,
        typography: ViewerTypographyConfig,
        content_width: u32,
    ) -> f32 {
        planned.table_projection.as_ref().map_or(0.0, |projection| {
            ViewerNodeMetrics::table_block_height(projection, typography, content_width as usize)
        })
    }

    pub(super) fn accordion_or_default_height(
        planned: &PlannedNode,
        typography: ViewerTypographyConfig,
        metrics: Option<&ViewerNodePlanMetrics>,
    ) -> f32 {
        Self::accordion_height_with_metrics(planned, typography, metrics).unwrap_or_else(|| {
            metrics.map_or_else(
                || ViewerNodeMetrics::body_line_height(typography),
                |metrics| metrics.body_row_height(),
            ) * 2.0
        })
    }

    pub(super) fn content_width(viewport_width: f32, height_mode: ViewerHeightMode) -> u32 {
        let width = viewport_width.round().max(1.0) as u32;
        match height_mode {
            ViewerHeightMode::InteractivePreview => width
                .saturating_sub(
                    u32::from(KDV_INTERACTIVE_PREVIEW_SURFACE_HORIZONTAL_PADDING_PX) * 2,
                )
                .max(1),
            ViewerHeightMode::ExportSurface => width
                .saturating_sub(u32::from(KDV_VIEWER_SURFACE_PADDING_PX) * 2)
                .max(1),
        }
    }

    pub(super) fn diagram_layout_width(context: MediaHeightContext<'_>) -> u32 {
        match context.height_mode {
            ViewerHeightMode::InteractivePreview => context.viewport_width,
            ViewerHeightMode::ExportSurface => context.content_width.max(1),
        }
    }
}
