use super::{
    ParagraphLayout, ViewerNodeContext, ViewerNodePlan, ViewerNodePlanBuilder,
    ViewerNodePlanMetrics, ViewerNodePlanner, ViewerTableRowMetrics,
};
use crate::viewer::types::ViewerInput;
use katana_markdown_model::KmmNodeKind;
use std::collections::BTreeMap;

impl ViewerNodePlanner {
    pub(super) fn create_with_layout(
        input: &ViewerInput,
        scroll_y: f32,
        paragraph_layout: ParagraphLayout,
    ) -> ViewerNodePlan {
        Self::create_with_layout_and_metrics(input, scroll_y, paragraph_layout, None)
    }

    pub(super) fn create_with_layout_and_metrics(
        input: &ViewerInput,
        scroll_y: f32,
        paragraph_layout: ParagraphLayout,
        metrics: Option<ViewerNodePlanMetrics>,
    ) -> ViewerNodePlan {
        Self::create_with_layout_metrics_and_table_rows(
            input,
            scroll_y,
            paragraph_layout,
            metrics,
            None,
        )
    }

    pub(super) fn create_with_layout_and_table_rows<'a>(
        input: &'a ViewerInput,
        scroll_y: f32,
        paragraph_layout: ParagraphLayout,
        table_rows: Option<&'a BTreeMap<String, ViewerTableRowMetrics>>,
    ) -> ViewerNodePlan {
        Self::create_with_layout_metrics_and_table_rows(
            input,
            scroll_y,
            paragraph_layout,
            None,
            table_rows,
        )
    }

    pub(super) fn create_with_layout_metrics_and_table_rows<'a>(
        input: &'a ViewerInput,
        scroll_y: f32,
        paragraph_layout: ParagraphLayout,
        metrics: Option<ViewerNodePlanMetrics>,
        table_rows: Option<&'a BTreeMap<String, ViewerTableRowMetrics>>,
    ) -> ViewerNodePlan {
        let mut builder = ViewerNodePlanBuilder::new_with_layout_and_metrics(
            input,
            scroll_y,
            paragraph_layout,
            metrics,
        );
        builder.table_rows = table_rows;
        let mut footnote_separator_inserted = false;
        for (index, node) in
            Self::document_nodes_with_footnotes_last(&input.snapshot.document.nodes)
        {
            if matches!(node.kind, KmmNodeKind::FootnoteDefinition(_))
                && !footnote_separator_inserted
            {
                builder.push_footnote_separator(node);
                footnote_separator_inserted = true;
            }
            let context = ViewerNodeContext::top_level(&input.snapshot.document.nodes, index);
            builder.push_node(node, context);
        }
        builder.finish()
    }
}
