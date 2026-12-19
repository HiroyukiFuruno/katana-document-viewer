use super::super::super::media_height::ViewerHeightMode;
use super::super::super::planned_node::PlannedNode;
use super::super::super::types::{ViewerHtmlRole, ViewerNodeKind};
use super::super::context::ViewerNodeContext;
use super::super::{ParagraphLayout, ViewerNodePlanBuilder};
use crate::export_surface_line::LIST_MARKER_COLUMN_WIDTH;
use crate::preview_surface::{
    KDV_INTERACTIVE_PREVIEW_SURFACE_HORIZONTAL_PADDING_PX, KDV_VIEWER_SURFACE_PADDING_PX,
};
use katana_markdown_model::KmmNode;

const CANONICAL_BODY_ROW_HEIGHT_RATIO: f32 = 1.5;
const HTML_BODY_LINE_HEIGHT_RATIO: f32 = 1.5;
const HTML_HEADING_CONTENT_HEIGHT_RATIO: f32 = 2.25;
const HTML_TOP_ADJUSTMENT_PX: f32 = 7.0;
const HTML_PARENT_ROW_EXTRA_PX: f32 = 1.0;

impl<'a> ViewerNodePlanBuilder<'a> {
    pub(super) fn html_content_height(&self, planned: &PlannedNode, planned_height: f32) -> f32 {
        if !matches!(self.paragraph_layout, ParagraphLayout::SoftWrap) {
            return planned_height;
        }
        match &planned.kind {
            ViewerNodeKind::Html {
                role: ViewerHtmlRole::Heading { level, .. },
            } => self.metrics.map_or_else(
                || {
                    f32::from(self.input.typography.preview_font_size)
                        * HTML_HEADING_CONTENT_HEIGHT_RATIO
                },
                |metrics| metrics.heading_row_height(*level),
            ),
            ViewerNodeKind::Html {
                role: ViewerHtmlRole::BadgeRow,
            } => self.html_parent_line_height() + HTML_PARENT_ROW_EXTRA_PX,
            ViewerNodeKind::Html {
                role: ViewerHtmlRole::Centered,
            } => self.html_centered_content_height(planned),
            ViewerNodeKind::Rule => self.html_body_line_height(),
            _ => planned_height,
        }
    }

    fn html_centered_content_height(&self, planned: &PlannedNode) -> f32 {
        if planned
            .spans
            .iter()
            .any(|span| !span.link_target.is_empty())
        {
            return self.html_parent_line_height() + HTML_PARENT_ROW_EXTRA_PX;
        }
        self.html_body_line_height()
    }

    pub(super) fn uses_interactive_html_allocation(kind: &ViewerNodeKind) -> bool {
        matches!(
            kind,
            ViewerNodeKind::Html {
                role: ViewerHtmlRole::Heading { .. }
                    | ViewerHtmlRole::Centered
                    | ViewerHtmlRole::BadgeRow
            }
        )
    }

    pub(super) fn html_body_line_height(&self) -> f32 {
        self.metrics.map_or_else(
            || f32::from(self.input.typography.preview_font_size) * HTML_BODY_LINE_HEIGHT_RATIO,
            |metrics| metrics.body_row_height(),
        )
    }

    pub(super) fn html_top_adjustment(&self) -> f32 {
        HTML_TOP_ADJUSTMENT_PX
    }

    pub(super) fn html_parent_line_height(&self) -> f32 {
        self.html_body_line_height() + self.html_top_adjustment()
    }

    pub(super) fn html_anchor_advance(&self, content_height: f32) -> f32 {
        self.html_parent_line_height().max(content_height) + self.html_body_line_height()
            - self.html_top_adjustment()
    }

    pub(super) fn html_following_paragraph_gap(&self, content_height: f32) -> f32 {
        self.html_anchor_advance(content_height) + self.html_top_adjustment() - content_height
    }

    pub(super) fn canonical_body_row_height(&self) -> f32 {
        self.metrics.map_or_else(
            || f32::from(self.input.typography.preview_font_size) * CANONICAL_BODY_ROW_HEIGHT_RATIO,
            |metrics| metrics.body_row_height(),
        )
    }

    pub(super) fn planned_node_x(
        node: &KmmNode,
        planned: &PlannedNode,
        context: ViewerNodeContext<'_>,
    ) -> f32 {
        let kind = &planned.kind;
        if matches!(kind, ViewerNodeKind::Html { .. }) {
            return f32::from(planned.html_margin_left());
        }
        if !matches!(kind, ViewerNodeKind::Code { .. }) {
            return 0.0;
        }
        if !Self::source_has_indented_fence(node) && !context.is_adjacent_to_list(node) {
            return 0.0;
        }
        LIST_MARKER_COLUMN_WIDTH as f32
    }

    fn source_has_indented_fence(node: &KmmNode) -> bool {
        node.source.line_column_range.start.column > 1
            || node
                .source
                .raw
                .text
                .lines()
                .find(|line| !line.trim().is_empty())
                .is_some_and(|line| line.starts_with(' '))
    }

    pub(in super::super) fn height_mode(&self) -> ViewerHeightMode {
        match self.paragraph_layout {
            ParagraphLayout::SoftWrap => ViewerHeightMode::InteractivePreview,
            ParagraphLayout::PreserveSourceRows => ViewerHeightMode::ExportSurface,
        }
    }

    fn content_width(&self) -> f32 {
        let horizontal_padding = match self.height_mode() {
            ViewerHeightMode::InteractivePreview => {
                f32::from(KDV_INTERACTIVE_PREVIEW_SURFACE_HORIZONTAL_PADDING_PX) * 2.0
            }
            ViewerHeightMode::ExportSurface => f32::from(KDV_VIEWER_SURFACE_PADDING_PX) * 2.0,
        };
        (self.input.viewport.width - horizontal_padding).max(1.0)
    }

    pub(super) fn planned_rect_width(&self, x: f32, kind: &ViewerNodeKind) -> f32 {
        let local_indent = x.max(0.0);
        let width = match self.paragraph_layout {
            ParagraphLayout::SoftWrap => self.content_width(),
            ParagraphLayout::PreserveSourceRows
                if x > 0.0 && matches!(kind, ViewerNodeKind::Code { .. }) =>
            {
                self.input.viewport.width
            }
            ParagraphLayout::PreserveSourceRows => self.content_width(),
        };
        (width - local_indent).max(1.0)
    }
}
