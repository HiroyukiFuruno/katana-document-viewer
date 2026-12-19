use super::super::super::media_height::{ViewerHeightProfile, ViewerMediaHeight};
use super::super::super::metrics::ViewerNodeMetrics;
use super::super::super::planned_node::PlannedNode;
use super::super::super::types::{ViewerHtmlRole, ViewerNodeKind};
use super::super::context::ViewerNodeContext;
use super::super::{ParagraphLayout, ViewerNodePlanBuilder};
use crate::viewer::types::ViewerRect;
use katana_markdown_model::KmmNode;

const KATANA_RULE_AFTER_CENTERED_HTML_LINE_OFFSET_PX: u16 = 9;

impl<'a> ViewerNodePlanBuilder<'a> {
    pub(in super::super) fn push_planned_node(
        &mut self,
        node: &KmmNode,
        planned: PlannedNode,
        context: ViewerNodeContext<'_>,
    ) {
        if self.try_merge_soft_paragraph(node, &planned) {
            return;
        }
        if self.nodes.is_empty()
            && matches!(self.paragraph_layout, ParagraphLayout::SoftWrap)
            && matches!(planned.kind, ViewerNodeKind::Heading { .. })
        {
            self.y += self.canonical_body_row_height();
        }
        if self.should_insert_gap_before(&planned.kind) {
            self.y += self.block_gap_before(&planned.kind);
        }
        let rect = self.planned_rect(node, &planned, context);
        self.y += rect.height;
        self.commit_planned_node(planned, rect);
    }

    fn planned_rect(
        &self,
        node: &KmmNode,
        planned: &PlannedNode,
        context: ViewerNodeContext<'_>,
    ) -> ViewerRect {
        let x = Self::planned_node_x(node, planned, context);
        let width = self.planned_rect_width(x, &planned.kind);
        ViewerRect {
            x,
            y: self.y,
            width,
            height: self.planned_rect_height(node, planned),
        }
    }

    fn planned_rect_height(&self, node: &KmmNode, planned: &PlannedNode) -> f32 {
        if let (Some(metrics), ViewerNodeKind::Heading { level }) = (self.metrics, &planned.kind) {
            return ViewerNodeMetrics::markdown_heading_height_with_profile(
                *level,
                &planned.text,
                self.input.typography,
                &metrics,
            );
        }
        if matches!(planned.kind, ViewerNodeKind::Table)
            && let Some(metrics) = self
                .table_rows
                .and_then(|rows| rows.get(&planned.node_id.0))
        {
            return metrics.total_height();
        }
        self.html_data_image_height(planned).unwrap_or_else(|| {
            self.html_content_height(
                planned,
                self.planned_height(node, planned, self.input.viewport.width),
            )
        })
    }

    fn html_data_image_height(&self, planned: &PlannedNode) -> Option<f32> {
        if !matches!(self.paragraph_layout, ParagraphLayout::SoftWrap)
            || !matches!(
                planned.kind,
                ViewerNodeKind::Html {
                    role: ViewerHtmlRole::Centered
                }
            )
        {
            return None;
        }
        ViewerMediaHeight::html_data_image_height(
            planned,
            self.input.viewport.width,
            self.height_mode(),
        )
    }

    fn planned_height(&self, node: &KmmNode, planned: &PlannedNode, width: f32) -> f32 {
        ViewerMediaHeight::block_height_with_metrics(
            self.graph.as_ref(),
            &self.input.artifacts,
            node,
            planned,
            self.input.typography,
            width,
            ViewerHeightProfile {
                mode: self.height_mode(),
                metrics: self.metrics.as_ref(),
            },
        )
    }

    fn commit_planned_node(&mut self, planned: PlannedNode, rect: ViewerRect) {
        let rule_line_offset_px = self.rule_line_offset_px(&planned.kind);
        let artifact_id = planned
            .reference
            .as_ref()
            .map(|reference| reference.artifact_id.clone());
        if let Some(reference) = &planned.reference {
            self.push_asset_reference(reference, rect);
        }
        self.nodes
            .push(planned.into_node(rect, artifact_id, rule_line_offset_px));
    }

    fn rule_line_offset_px(&self, next_kind: &ViewerNodeKind) -> u16 {
        if !matches!(next_kind, ViewerNodeKind::Rule)
            || matches!(self.paragraph_layout, ParagraphLayout::SoftWrap)
        {
            return 0;
        }
        match self.nodes.last().map(|node| &node.kind) {
            Some(ViewerNodeKind::Html {
                role: ViewerHtmlRole::Centered,
            }) => KATANA_RULE_AFTER_CENTERED_HTML_LINE_OFFSET_PX,
            _ => 0,
        }
    }
}
