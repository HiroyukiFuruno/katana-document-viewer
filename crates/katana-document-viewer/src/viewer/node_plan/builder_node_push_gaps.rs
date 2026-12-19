use super::super::super::types::{ViewerHtmlRole, ViewerNodeKind};
use super::super::{PREVIEW_BLOCK_GAP, ParagraphLayout, ViewerNodePlanBuilder};

const HTML_H1_TRAILING_GAP_PX: f32 = 1.0;

impl<'a> ViewerNodePlanBuilder<'a> {
    pub(super) fn should_insert_gap_before(&self, next_kind: &ViewerNodeKind) -> bool {
        let Some(previous) = self.nodes.last() else {
            return false;
        };
        !matches!(
            (&previous.kind, next_kind),
            (
                ViewerNodeKind::Rule,
                ViewerNodeKind::FootnoteDefinition { .. }
            ) | (
                ViewerNodeKind::FootnoteDefinition { .. },
                ViewerNodeKind::FootnoteDefinition { .. }
            )
        )
    }

    pub(in super::super) fn block_gap(&self) -> f32 {
        match self.paragraph_layout {
            ParagraphLayout::SoftWrap => PREVIEW_BLOCK_GAP,
            ParagraphLayout::PreserveSourceRows => 0.0,
        }
    }

    pub(super) fn block_gap_before(&self, next_kind: &ViewerNodeKind) -> f32 {
        if matches!(self.paragraph_layout, ParagraphLayout::PreserveSourceRows) {
            return 0.0;
        }
        let previous = &self.nodes[self.nodes.len() - 1];
        self.native_anchor_gap_before(previous, next_kind)
            .unwrap_or_else(|| self.default_block_gap_before(&previous.kind, next_kind))
    }

    fn native_anchor_gap_before(
        &self,
        previous: &super::super::super::types::ViewerNode,
        next_kind: &ViewerNodeKind,
    ) -> Option<f32> {
        if Self::uses_interactive_html_allocation(&previous.kind) {
            let heading_adjustment = Self::html_h1_trailing_gap(&previous.kind);
            if Self::uses_interactive_html_allocation(next_kind) {
                return Some(
                    self.html_anchor_advance(previous.rect.height) - previous.rect.height
                        + heading_adjustment,
                );
            }
            if matches!(next_kind, ViewerNodeKind::Paragraph) {
                return Some(
                    self.html_following_paragraph_gap(previous.rect.height) + heading_adjustment,
                );
            }
        }
        if matches!(previous.kind, ViewerNodeKind::Heading { .. })
            && Self::uses_interactive_html_allocation(next_kind)
        {
            return Some(self.html_body_line_height() - self.html_top_adjustment());
        }
        None
    }

    fn html_h1_trailing_gap(kind: &ViewerNodeKind) -> f32 {
        if matches!(
            kind,
            ViewerNodeKind::Html {
                role: ViewerHtmlRole::Heading { level: 1, .. }
            }
        ) {
            HTML_H1_TRAILING_GAP_PX
        } else {
            0.0
        }
    }

    fn default_block_gap_before(
        &self,
        previous_kind: &ViewerNodeKind,
        next_kind: &ViewerNodeKind,
    ) -> f32 {
        self.html_rule_gap_before(previous_kind, next_kind)
            .or_else(|| self.canonical_block_gap_before(previous_kind, next_kind))
            .unwrap_or_else(|| self.fixed_block_gap_before(previous_kind, next_kind))
    }

    fn html_rule_gap_before(
        &self,
        previous_kind: &ViewerNodeKind,
        next_kind: &ViewerNodeKind,
    ) -> Option<f32> {
        if matches!(previous_kind, ViewerNodeKind::Paragraph)
            && matches!(next_kind, ViewerNodeKind::Rule)
        {
            return Some(self.html_body_line_height());
        }
        if matches!(previous_kind, ViewerNodeKind::Rule)
            && matches!(next_kind, ViewerNodeKind::Heading { .. })
        {
            return Some(
                self.metrics
                    .and_then(|metrics| metrics.rule_to_heading_gap())
                    .unwrap_or_else(|| self.html_body_line_height()),
            );
        }
        None
    }

    fn canonical_block_gap_before(
        &self,
        previous_kind: &ViewerNodeKind,
        next_kind: &ViewerNodeKind,
    ) -> Option<f32> {
        match (previous_kind, next_kind) {
            (
                ViewerNodeKind::Heading { .. } | ViewerNodeKind::Paragraph,
                ViewerNodeKind::Heading { .. } | ViewerNodeKind::Paragraph,
            ) => Some(self.canonical_body_row_height()),
            (ViewerNodeKind::Heading { .. }, ViewerNodeKind::List)
            | (ViewerNodeKind::List, ViewerNodeKind::Heading { .. }) => {
                Some(self.canonical_body_row_height())
            }
            (ViewerNodeKind::Html { .. }, ViewerNodeKind::Rule) => {
                Some(self.canonical_body_row_height())
            }
            _ => None,
        }
    }

    fn fixed_block_gap_before(
        &self,
        previous_kind: &ViewerNodeKind,
        next_kind: &ViewerNodeKind,
    ) -> f32 {
        match (previous_kind, next_kind) {
            (ViewerNodeKind::Table, ViewerNodeKind::Heading { .. }) => {
                self.canonical_body_row_height() + 6.0
            }
            (ViewerNodeKind::Heading { .. }, ViewerNodeKind::Table) => {
                self.canonical_body_row_height()
            }
            (ViewerNodeKind::Diagram { .. }, ViewerNodeKind::Heading { level }) => {
                self.metrics.map_or(PREVIEW_BLOCK_GAP, |metrics| {
                    metrics.diagram_to_heading_gap(*level)
                })
            }
            (ViewerNodeKind::Paragraph, ViewerNodeKind::Html { .. }) => {
                self.html_body_line_height() - self.html_top_adjustment()
            }
            (ViewerNodeKind::Heading { level }, ViewerNodeKind::Diagram { .. }) => self
                .metrics
                .and_then(|metrics| metrics.heading_to_diagram_gap(*level))
                .unwrap_or(6.0),
            _ => PREVIEW_BLOCK_GAP,
        }
    }
}
