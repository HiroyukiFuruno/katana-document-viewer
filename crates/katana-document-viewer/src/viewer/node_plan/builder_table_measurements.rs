use crate::{ViewerInput, ViewerTableProjection};
use std::collections::BTreeMap;

impl super::ViewerNodePlanner {
    /// Uses measured heights for the supplied tables; other tables retain their normal layout.
    /// Measurements must correspond to this input's content, viewport, and typography.
    pub fn create_with_table_rows(
        input: &ViewerInput,
        scroll_y: f32,
        table_rows: &BTreeMap<String, ViewerTableRowMetrics>,
    ) -> Result<super::ViewerNodePlan, ViewerTableMeasurementError> {
        Self::plan_with_measured_table_rows(input, scroll_y, table_rows, None)
    }

    /// Applies text and table measurements to the same interactive layout.
    pub fn create_with_metrics_and_table_rows(
        input: &ViewerInput,
        scroll_y: f32,
        metrics: super::ViewerNodePlanMetrics,
        table_rows: &BTreeMap<String, ViewerTableRowMetrics>,
    ) -> Result<super::ViewerNodePlan, ViewerTableMeasurementError> {
        Self::plan_with_measured_table_rows(input, scroll_y, table_rows, Some(metrics))
    }

    fn plan_with_measured_table_rows(
        input: &ViewerInput,
        scroll_y: f32,
        table_rows: &BTreeMap<String, ViewerTableRowMetrics>,
        metrics: Option<super::ViewerNodePlanMetrics>,
    ) -> Result<super::ViewerNodePlan, ViewerTableMeasurementError> {
        validate(input, table_rows)?;
        let plan = if let Some(metrics) = metrics {
            Self::create_with_layout_metrics_and_table_rows(
                input,
                scroll_y,
                super::ParagraphLayout::SoftWrap,
                Some(metrics),
                Some(table_rows),
            )
        } else {
            Self::create_with_layout_and_table_rows(
                input,
                scroll_y,
                super::ParagraphLayout::SoftWrap,
                Some(table_rows),
            )
        };
        validate_planned_tables(&plan, table_rows)?;
        Ok(plan)
    }
}

fn validate_planned_tables(
    plan: &super::ViewerNodePlan,
    table_rows: &BTreeMap<String, ViewerTableRowMetrics>,
) -> Result<(), ViewerTableMeasurementError> {
    for node_id in table_rows.keys() {
        if !plan.nodes.iter().any(|node| {
            node.node_id.0 == *node_id && matches!(node.kind, super::ViewerNodeKind::Table)
        }) {
            return Err(ViewerTableMeasurementError::UnplannedTable(node_id.clone()));
        }
    }
    Ok(())
}

/// Logical pixel heights measured by the renderer for a table's visible rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewerTableRowMetrics {
    heights: Vec<u32>,
    total: u32,
}

impl ViewerTableRowMetrics {
    /// Rounds each measured row up to a logical pixel. Invalid or overflowing measurements fail.
    #[must_use]
    pub fn try_new(heights: &[f32]) -> Option<Self> {
        let mut rounded = Vec::with_capacity(heights.len());
        let mut total = 0_u32;
        for height in heights {
            if !height.is_finite()
                || *height <= 0.0
                || f64::from(*height).ceil() > f64::from(u32::MAX)
            {
                return None;
            }
            let height = height.ceil() as u32;
            total = total.checked_add(height)?;
            rounded.push(height);
        }
        Some(Self {
            heights: rounded,
            total,
        })
    }

    #[must_use]
    pub fn rounded_heights(&self) -> &[u32] {
        &self.heights
    }

    pub(super) fn total_height(&self) -> f32 {
        self.total as f32
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ViewerTableMeasurementError {
    #[error("unknown table node: {0}")]
    UnknownTable(String),
    #[error("table node is not present in the layout: {0}")]
    UnplannedTable(String),
    #[error("table {node_id} has {actual} measured rows; expected {expected}")]
    RowCountMismatch {
        node_id: String,
        expected: usize,
        actual: usize,
    },
}

pub(super) fn validate(
    input: &ViewerInput,
    measurements: &BTreeMap<String, ViewerTableRowMetrics>,
) -> Result<(), ViewerTableMeasurementError> {
    let projections = ViewerTableProjection::from_input(input);
    for (node_id, metrics) in measurements {
        let projection = projections
            .get(node_id)
            .ok_or_else(|| ViewerTableMeasurementError::UnknownTable(node_id.clone()))?;
        if metrics.heights.len() != projection.rows.len() {
            return Err(ViewerTableMeasurementError::RowCountMismatch {
                node_id: node_id.clone(),
                expected: projection.rows.len(),
                actual: metrics.heights.len(),
            });
        }
    }
    Ok(())
}
