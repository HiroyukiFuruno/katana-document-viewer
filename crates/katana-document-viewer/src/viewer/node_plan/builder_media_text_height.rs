#[path = "builder_media_details_body.rs"]
mod details_body;

use super::super::metrics::ViewerNodeMetrics;
use super::super::planned_node::PlannedNode;
use super::super::types::{ViewerHtmlRole, ViewerNodeKind, ViewerNodePlanMetrics, ViewerTextSpan};
use super::ViewerMediaHeight;
use super::span_line_counter::SpanLineCounter;
use crate::html_sanitizer::HtmlFragmentNormalizer;
use crate::viewer::settings_update::ViewerTypographyConfig;

#[cfg(test)]
#[path = "builder_media_text_height_tests.rs"]
mod tests;

impl ViewerMediaHeight {
    #[cfg(test)]
    pub(super) fn text_height(
        planned: &PlannedNode,
        typography: ViewerTypographyConfig,
        content_width: u32,
    ) -> Option<f32> {
        Self::text_height_with_metrics(planned, typography, content_width, None)
    }

    pub(super) fn text_height_with_metrics(
        planned: &PlannedNode,
        typography: ViewerTypographyConfig,
        content_width: u32,
        metrics: Option<&ViewerNodePlanMetrics>,
    ) -> Option<f32> {
        if Self::uses_no_wrap_html_text_height(planned) {
            return Some(Self::body_line_height(typography, metrics));
        }
        if Self::uses_span_text_height(&planned.kind) {
            return Some(Self::span_or_block_text_height(
                planned,
                typography,
                content_width,
                metrics,
            ));
        }
        Self::list_or_table_text_height(planned, typography, content_width, metrics)
    }

    #[cfg(test)]
    pub(super) fn accordion_height(
        planned: &PlannedNode,
        typography: ViewerTypographyConfig,
    ) -> Option<f32> {
        Self::accordion_height_with_metrics(planned, typography, None)
    }

    pub(super) fn accordion_height_with_metrics(
        planned: &PlannedNode,
        typography: ViewerTypographyConfig,
        metrics: Option<&ViewerNodePlanMetrics>,
    ) -> Option<f32> {
        let body = details_body::details_body(&planned.source.raw.text)?;
        let body_lines = body.lines().filter(|line| !line.trim().is_empty()).count();
        let line_count = body_lines.saturating_add(1).max(2);
        let row_height = metrics.map_or_else(
            || ViewerNodeMetrics::body_line_height(typography),
            |metrics| metrics.body_row_height(),
        );
        Some(line_count as f32 * row_height)
    }

    fn span_or_block_text_height(
        planned: &PlannedNode,
        typography: ViewerTypographyConfig,
        content_width: u32,
        metrics: Option<&ViewerNodePlanMetrics>,
    ) -> f32 {
        Self::span_text_height_with_metrics(planned, typography, content_width, metrics)
            .unwrap_or_else(|| {
                Self::block_text_height(
                    &planned.kind,
                    &planned.text,
                    typography,
                    content_width,
                    metrics,
                )
            })
    }

    fn list_or_table_text_height(
        planned: &PlannedNode,
        typography: ViewerTypographyConfig,
        content_width: u32,
        metrics: Option<&ViewerNodePlanMetrics>,
    ) -> Option<f32> {
        matches!(planned.kind, ViewerNodeKind::List).then(|| {
            Self::block_text_height(
                &planned.kind,
                &planned.text,
                typography,
                content_width,
                metrics,
            )
        })
    }

    fn block_text_height(
        kind: &ViewerNodeKind,
        text: &str,
        typography: ViewerTypographyConfig,
        content_width: u32,
        metrics: Option<&ViewerNodePlanMetrics>,
    ) -> f32 {
        ViewerNodeMetrics::block_height_with_profile(
            kind,
            text,
            typography,
            content_width as usize,
            metrics,
        )
    }

    fn uses_span_text_height(kind: &ViewerNodeKind) -> bool {
        matches!(
            kind,
            ViewerNodeKind::Paragraph
                | ViewerNodeKind::BlockQuote
                | ViewerNodeKind::Alert { .. }
                | ViewerNodeKind::FootnoteDefinition { .. }
                | ViewerNodeKind::Raw
                | ViewerNodeKind::Html {
                    role: ViewerHtmlRole::Generic
                        | ViewerHtmlRole::Left
                        | ViewerHtmlRole::Centered
                        | ViewerHtmlRole::Right
                }
        )
    }

    fn uses_no_wrap_html_text_height(planned: &PlannedNode) -> bool {
        matches!(planned.kind, ViewerNodeKind::Html { .. })
            && HtmlFragmentNormalizer::has_malformed_image_source_attribute(
                &planned.source.raw.text,
            )
    }

    #[cfg(test)]
    fn span_text_height(
        planned: &PlannedNode,
        typography: ViewerTypographyConfig,
        content_width: u32,
    ) -> Option<f32> {
        Self::span_text_height_with_metrics(planned, typography, content_width, None)
    }

    fn span_text_height_with_metrics(
        planned: &PlannedNode,
        typography: ViewerTypographyConfig,
        content_width: u32,
        metrics: Option<&ViewerNodePlanMetrics>,
    ) -> Option<f32> {
        if matches!(planned.kind, ViewerNodeKind::Alert { .. }) {
            return Some(Self::block_text_height(
                &planned.kind,
                &planned.text,
                typography,
                content_width,
                metrics,
            ));
        }
        let fallback_spans;
        let spans = if planned.spans.is_empty() {
            if planned.text.is_empty() {
                return None;
            }
            fallback_spans = vec![ViewerTextSpan::plain(&planned.text)];
            &fallback_spans
        } else {
            &planned.spans
        };
        let line_count = SpanLineCounter::count(spans, content_width, typography);
        Some(line_count as f32 * Self::body_line_height(typography, metrics))
    }

    fn body_line_height(
        typography: ViewerTypographyConfig,
        metrics: Option<&ViewerNodePlanMetrics>,
    ) -> f32 {
        metrics.map_or_else(
            || ViewerNodeMetrics::body_line_height(typography),
            |metrics| metrics.body_row_height(),
        )
    }
}
