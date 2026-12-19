use super::adapter_slideshow;
use super::adapter_types::{KucViewerAdapter, KucViewerPlan};
use crate::document_viewer::config::KucViewerConfig;
use crate::document_viewer::error::KucViewerError;
use crate::document_viewer::node_factory::KucNodeFactory;
use crate::preview_theme_bridge::{KucThemeBridge, MeasurementHosts};
use katana_document_viewer::{
    PreviewOutput, ViewerNode, ViewerNodeKind, ViewerTableProjection, ViewerTableRowMetrics,
};
use katana_document_viewer::{ViewerNodePlan, ViewerNodePlanner};
use katana_ui_core::atom::Text;
use katana_ui_core::layout::{Column, ScrollArea, ScrollAxis};
use katana_ui_core::render_model::{UiDimension, UiNode, UiNodeKind, UiTree};
use katana_ui_core::surface::{PaintRequest, SurfaceMetrics};
use katana_ui_core_storybook::UiTreeRenderArea;
use std::collections::BTreeMap;

const EMPTY_VIEWER_TEXT: &str = "empty document";
const TABLE_CELL_PAD_Y: f32 = 4.0;

fn table_cell_height(body_height: f32, lines: usize) -> f32 {
    if lines <= 1 {
        body_height.round().max(1.0)
    } else {
        (body_height * lines as f32).ceil()
    }
}

impl KucViewerAdapter {
    #[cfg(test)]
    pub fn render(
        &self,
        output: &PreviewOutput,
        config: &KucViewerConfig,
    ) -> Result<KucViewerPlan, KucViewerError> {
        self.render_with_hosts(output, config, &mut MeasurementHosts::default())
    }

    pub(super) fn render_with_hosts(
        &self,
        output: &PreviewOutput,
        config: &KucViewerConfig,
        hosts: &mut MeasurementHosts,
    ) -> Result<KucViewerPlan, KucViewerError> {
        let table_row_metrics = Self::table_row_metrics(output, config, hosts)?;
        let node_plan = Self::node_plan(output, config, table_row_metrics.as_ref())?;
        let (viewer_child, added_height) = Self::viewer_child(
            output,
            &node_plan,
            config,
            table_row_metrics.as_ref(),
            hosts,
        )?;
        let content_height = Self::content_height(output, &node_plan, config) + added_height;
        let paint_request =
            Self::paint_request(config, output, &node_plan, content_height, viewer_child);
        Ok(KucViewerPlan {
            paint_request,
            node_plan,
            content_height,
        })
    }

    fn node_plan(
        output: &PreviewOutput,
        config: &KucViewerConfig,
        table_row_metrics: Option<&BTreeMap<String, ViewerTableRowMetrics>>,
    ) -> Result<ViewerNodePlan, KucViewerError> {
        let metrics = if config.export_surface {
            None
        } else {
            Some(
                KucThemeBridge::viewer_node_plan_metrics(output.input.typography)
                    .map_err(KucViewerError::ViewerMetrics)?,
            )
        };
        if output.input.viewport == config.viewport {
            return Self::node_plan_for_input(
                output,
                &output.input,
                config.export_surface,
                metrics,
                table_row_metrics,
            );
        }
        let mut input = output.input.clone();
        input.viewport = config.viewport;
        Self::node_plan_for_input(
            output,
            &input,
            config.export_surface,
            metrics,
            table_row_metrics,
        )
    }

    fn node_plan_for_input(
        output: &PreviewOutput,
        input: &katana_document_viewer::ViewerInput,
        export_surface: bool,
        metrics: Option<katana_document_viewer::ViewerNodePlanMetrics>,
        table_row_metrics: Option<&BTreeMap<String, ViewerTableRowMetrics>>,
    ) -> Result<ViewerNodePlan, KucViewerError> {
        if export_surface {
            return Ok(ViewerNodePlanner::create_export_surface(
                input,
                output.scroll_offset,
            ));
        }
        let metrics = metrics.ok_or_else(|| {
            KucViewerError::ViewerMetrics(
                "interactive viewer metrics were not provided".to_string(),
            )
        })?;
        // 表の計測時に同一 viewport の計画に存在する表だけを選んでいる。
        let rows = table_row_metrics.ok_or_else(|| {
            KucViewerError::ViewerMetrics(
                "interactive table row metrics were not provided".to_string(),
            )
        })?;
        ViewerNodePlanner::create_with_metrics_and_table_rows(
            input,
            output.scroll_offset,
            metrics,
            rows,
        )
        .map_err(|error| KucViewerError::ViewerMetrics(error.to_string()))
    }

    fn paint_request(
        config: &KucViewerConfig,
        output: &PreviewOutput,
        node_plan: &ViewerNodePlan,
        content_height: f32,
        viewer_child: UiNode,
    ) -> PaintRequest {
        PaintRequest::new(config.window_id.clone(), Self::metrics(config)).with_tree(Self::tree(
            config,
            output,
            node_plan,
            content_height,
            viewer_child,
        ))
    }

    fn metrics(config: &KucViewerConfig) -> SurfaceMetrics {
        SurfaceMetrics::new(
            config.viewport.width,
            config.viewport.height,
            config.scale_factor,
            config.dpi,
        )
    }

    fn tree(
        config: &KucViewerConfig,
        output: &PreviewOutput,
        node_plan: &ViewerNodePlan,
        content_height: f32,
        viewer_child: UiNode,
    ) -> UiTree {
        let scroll: UiNode = ScrollArea::new()
            .axis(ScrollAxis::Vertical)
            .viewport(
                Self::logical_extent(config.viewport.width),
                Self::logical_extent(config.viewport.height),
            )
            .content_extent(
                Self::logical_extent(config.viewport.width),
                Self::logical_extent(content_height),
            )
            .offset(0, Self::logical_extent(output.scroll_offset))
            .child(viewer_child)
            .into();
        let viewer = Self::fullscreen_diagram_child(config, output, node_plan).unwrap_or(scroll);
        UiTree::new(
            adapter_slideshow::viewer_root_with_controls(viewer, output, config)
                .theme(&config.theme),
        )
    }
}

#[path = "adapter_measurement.rs"]
mod measurement;
#[cfg(test)]
#[path = "adapter_tests.rs"]
mod tests;
#[path = "adapter_viewer_child.rs"]
mod viewer_child;
