use super::{
    Artifact, BuildGraph, DIAGRAM_FALLBACK_HEIGHT, KmmNode, MATH_FALLBACK_HEIGHT, MATH_MAX_WIDTH,
    MediaHeightContext, PlannedNode, ViewerHeightMode, ViewerHeightProfile, ViewerHtmlRole,
    ViewerMediaHeight, ViewerNodeKind, ViewerTypographyConfig, data_image,
};

impl ViewerMediaHeight {
    pub(in crate::viewer::node_plan) fn html_data_image_height(
        planned: &PlannedNode,
        viewport_width: f32,
        height_mode: ViewerHeightMode,
    ) -> Option<f32> {
        data_image::HtmlDataImageHeight::height(
            planned,
            Self::content_width(viewport_width, height_mode),
            height_mode,
        )
    }

    #[cfg(test)]
    pub(in crate::viewer::node_plan) fn block_height(
        graph: Option<&BuildGraph>,
        artifacts: &[Artifact],
        node: &KmmNode,
        planned: &PlannedNode,
        typography: ViewerTypographyConfig,
        viewport_width: f32,
        height_mode: ViewerHeightMode,
    ) -> f32 {
        Self::block_height_with_metrics(
            graph,
            artifacts,
            node,
            planned,
            typography,
            viewport_width,
            ViewerHeightProfile {
                mode: height_mode,
                metrics: None,
            },
        )
    }

    pub(in crate::viewer::node_plan) fn block_height_with_metrics(
        graph: Option<&BuildGraph>,
        artifacts: &[Artifact],
        node: &KmmNode,
        planned: &PlannedNode,
        typography: ViewerTypographyConfig,
        viewport_width: f32,
        profile: ViewerHeightProfile<'_>,
    ) -> f32 {
        let content_width = Self::content_width(viewport_width, profile.mode);
        let context = MediaHeightContext {
            graph,
            artifacts,
            node,
            planned,
            typography,
            content_width,
            viewport_width: viewport_width.round().max(1.0) as u32,
            height_mode: profile.mode,
            metrics: profile.metrics,
        };
        if let Some(height) = Self::precomputed_height(context) {
            return height;
        }
        Self::kind_height(context)
    }

    pub(super) fn precomputed_height(context: MediaHeightContext<'_>) -> Option<f32> {
        if let Some(height) = data_image::HtmlDataImageHeight::height(
            context.planned,
            context.content_width,
            context.height_mode,
        ) {
            return Some(height);
        }
        if context.height_mode == ViewerHeightMode::ExportSurface
            && let Some(height) = Self::preferred_surface_height(
                context.graph,
                context.node,
                context.planned,
                context.typography,
            )
        {
            return Some(height);
        }
        Self::text_height_with_metrics(
            context.planned,
            context.typography,
            context.content_width,
            context.metrics,
        )
    }

    fn default_planned_height(context: MediaHeightContext<'_>) -> f32 {
        Self::fallback_node_height_with_metrics(
            context.graph,
            context.node,
            context.planned,
            context.typography,
            context.content_width,
            &context.planned.kind,
            ViewerHeightProfile {
                mode: context.height_mode,
                metrics: context.metrics,
            },
        )
    }

    pub(super) fn kind_height(context: MediaHeightContext<'_>) -> f32 {
        match &context.planned.kind {
            ViewerNodeKind::Diagram { kind } => Self::diagram_or_fallback_height(
                context.artifacts,
                context.planned,
                *kind,
                DIAGRAM_FALLBACK_HEIGHT,
                Self::diagram_layout_width(context),
                context.height_mode,
            ),
            ViewerNodeKind::Math => {
                Self::svg_height(context.artifacts, context.planned, MATH_MAX_WIDTH)
                    .unwrap_or(MATH_FALLBACK_HEIGHT)
            }
            ViewerNodeKind::Table => {
                Self::table_height(context.planned, context.typography, context.content_width)
            }
            ViewerNodeKind::Image => {
                Self::image_or_text_height(context.artifacts, context.planned, context.typography)
            }
            ViewerNodeKind::Html {
                role: ViewerHtmlRole::Accordion,
            } => Self::accordion_or_default_height(
                context.planned,
                context.typography,
                context.metrics,
            ),
            _ => Self::default_planned_height(context),
        }
    }
}
