use super::super::types::{ViewerNodePlan, ViewerNodePlanMetrics};
use super::{ParagraphLayout, ViewerNodePlanner};
use crate::viewer::types::ViewerInput;

impl ViewerNodePlanner {
    pub fn create(input: &ViewerInput, scroll_y: f32) -> ViewerNodePlan {
        Self::create_with_layout(input, scroll_y, ParagraphLayout::SoftWrap)
    }

    pub fn create_export_surface(input: &ViewerInput, scroll_y: f32) -> ViewerNodePlan {
        Self::create_with_layout(input, scroll_y, ParagraphLayout::PreserveSourceRows)
    }

    pub fn create_with_metrics(
        input: &ViewerInput,
        scroll_y: f32,
        metrics: ViewerNodePlanMetrics,
    ) -> ViewerNodePlan {
        Self::create_with_layout_and_metrics(
            input,
            scroll_y,
            ParagraphLayout::SoftWrap,
            Some(metrics),
        )
    }

    pub fn create_export_surface_with_metrics(
        input: &ViewerInput,
        scroll_y: f32,
        metrics: ViewerNodePlanMetrics,
    ) -> ViewerNodePlan {
        Self::create_with_layout_and_metrics(
            input,
            scroll_y,
            ParagraphLayout::PreserveSourceRows,
            Some(metrics),
        )
    }
}
