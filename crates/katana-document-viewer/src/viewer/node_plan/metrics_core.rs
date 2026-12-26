use super::{
    BADGE_ROW_BLOCK_HEIGHT, BODY_LINE_HEIGHT, COMPACT_BODY_FONT_SIZE, COMPACT_BODY_LINE_HEIGHT,
    COMPACT_HEADING_1_BLOCK_HEIGHT, COMPACT_HEADING_2_BLOCK_HEIGHT,
    COMPACT_HEADING_DEFAULT_BLOCK_HEIGHT, COMPACT_LONG_HEADING_2_EXTRA_HEIGHT,
    DIAGRAM_BLOCK_HEIGHT, HEADING_1_BLOCK_HEIGHT, HEADING_2_BLOCK_HEIGHT,
    HEADING_DEFAULT_BLOCK_HEIGHT, LONG_HEADING_2_MIN_CHARS, MEDIA_BLOCK_HEIGHT, RULE_BLOCK_HEIGHT,
    SURFACE_CONTENT_WIDTH, ViewerCodeBlockMetrics, ViewerHtmlRole, ViewerNodeKind,
    ViewerNodeMetrics, ViewerNodePlanMetrics, ViewerTypographyConfig,
};

impl ViewerNodeMetrics {
    pub(in crate::viewer::node_plan) fn block_height(
        kind: &ViewerNodeKind,
        text: &str,
        typography: ViewerTypographyConfig,
    ) -> f32 {
        Self::block_height_with_width(kind, text, typography, SURFACE_CONTENT_WIDTH)
    }

    pub(in crate::viewer::node_plan) fn block_height_with_width(
        kind: &ViewerNodeKind,
        text: &str,
        typography: ViewerTypographyConfig,
        content_width: usize,
    ) -> f32 {
        Self::block_height_with_profile(kind, text, typography, content_width, None)
    }

    pub(in crate::viewer::node_plan) fn block_height_with_profile(
        kind: &ViewerNodeKind,
        text: &str,
        typography: ViewerTypographyConfig,
        content_width: usize,
        metrics: Option<&ViewerNodePlanMetrics>,
    ) -> f32 {
        match kind {
            ViewerNodeKind::Heading { level } => {
                Self::heading_with_optional_metrics(*level, text, typography, metrics)
            }
            ViewerNodeKind::Code { .. } | ViewerNodeKind::Math => {
                Self::code_block_height(text, typography)
            }
            ViewerNodeKind::Diagram { .. } => DIAGRAM_BLOCK_HEIGHT,
            ViewerNodeKind::Table => {
                Self::wrapped_body_height(text, typography, content_width, metrics)
            }
            ViewerNodeKind::Image => MEDIA_BLOCK_HEIGHT,
            ViewerNodeKind::Html { role } => {
                Self::html_block_height(*role, text, typography, content_width, metrics)
            }
            ViewerNodeKind::Alert { label } => {
                Self::alert_block_height(label, text, typography, content_width, metrics)
            }
            ViewerNodeKind::Rule => RULE_BLOCK_HEIGHT,
            _ => Self::wrapped_body_height(text, typography, content_width, metrics),
        }
    }

    pub(super) fn heading_with_optional_metrics(
        level: u8,
        text: &str,
        typography: ViewerTypographyConfig,
        metrics: Option<&ViewerNodePlanMetrics>,
    ) -> f32 {
        metrics.map_or_else(
            || Self::markdown_heading_height(level, text, typography),
            |metrics| Self::markdown_heading_height_with_profile(level, text, typography, metrics),
        )
    }

    pub(in crate::viewer::node_plan) fn body_line_height(
        typography: ViewerTypographyConfig,
    ) -> f32 {
        Self::scaled_text_height(BODY_LINE_HEIGHT, COMPACT_BODY_LINE_HEIGHT, typography)
    }

    #[cfg(test)]
    pub(in crate::viewer::node_plan) fn default_typography() -> ViewerTypographyConfig {
        ViewerTypographyConfig {
            preview_font_size: super::BASE_BODY_FONT_SIZE as u16,
        }
    }

    pub(super) fn html_block_height(
        role: ViewerHtmlRole,
        text: &str,
        typography: ViewerTypographyConfig,
        content_width: usize,
        metrics: Option<&ViewerNodePlanMetrics>,
    ) -> f32 {
        match role {
            ViewerHtmlRole::Heading { level, .. } => metrics.map_or_else(
                || Self::heading_height(level, typography),
                |metrics| metrics.heading_row_height(level),
            ),
            ViewerHtmlRole::BadgeRow => BADGE_ROW_BLOCK_HEIGHT,
            ViewerHtmlRole::Accordion => {
                metrics.map_or_else(
                    || Self::body_line_height(typography),
                    |metrics| metrics.body_row_height(),
                ) * 2.0
            }
            _ => Self::wrapped_body_height(text, typography, content_width, metrics),
        }
    }

    pub(super) fn code_block_height(text: &str, typography: ViewerTypographyConfig) -> f32 {
        ViewerCodeBlockMetrics::block_height(text, typography)
    }

    pub(super) fn heading_height(level: u8, typography: ViewerTypographyConfig) -> f32 {
        let (default_height, compact_height) = match level {
            1 => (HEADING_1_BLOCK_HEIGHT, COMPACT_HEADING_1_BLOCK_HEIGHT),
            2 => (HEADING_2_BLOCK_HEIGHT, COMPACT_HEADING_2_BLOCK_HEIGHT),
            _ => (
                HEADING_DEFAULT_BLOCK_HEIGHT,
                COMPACT_HEADING_DEFAULT_BLOCK_HEIGHT,
            ),
        };
        Self::scaled_text_height(default_height, compact_height, typography)
    }

    pub(super) fn markdown_heading_height(
        level: u8,
        text: &str,
        typography: ViewerTypographyConfig,
    ) -> f32 {
        let base_height = Self::heading_height(level, typography);
        if level != 2 || text.chars().count() < LONG_HEADING_2_MIN_CHARS {
            return base_height;
        }
        base_height
            + COMPACT_LONG_HEADING_2_EXTRA_HEIGHT
                * (f32::from(typography.preview_font_size) / COMPACT_BODY_FONT_SIZE)
    }

    pub(in crate::viewer::node_plan) fn markdown_heading_height_with_profile(
        level: u8,
        text: &str,
        typography: ViewerTypographyConfig,
        metrics: &ViewerNodePlanMetrics,
    ) -> f32 {
        metrics.heading_row_height(level) * Self::markdown_heading_height(level, text, typography)
            / Self::heading_height(level, typography)
    }
}
