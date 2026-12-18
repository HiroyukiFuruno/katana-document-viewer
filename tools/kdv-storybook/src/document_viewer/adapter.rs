use super::adapter_slideshow;
use super::adapter_types::{KucViewerAdapter, KucViewerPlan};
use crate::document_viewer::config::KucViewerConfig;
use crate::document_viewer::error::KucViewerError;
use crate::document_viewer::node_factory::KucNodeFactory;
use crate::preview_theme_bridge::KucThemeBridge;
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
    pub fn render(
        &self,
        output: &PreviewOutput,
        config: &KucViewerConfig,
    ) -> Result<KucViewerPlan, KucViewerError> {
        let table_row_metrics = Self::table_row_metrics(output, config)?;
        let node_plan = Self::node_plan(output, config, table_row_metrics.as_ref())?;
        let (viewer_child, added_height) =
            Self::viewer_child(output, &node_plan, config, table_row_metrics.as_ref())?;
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
        let provisional =
            ViewerNodePlanner::create_with_metrics(input, output.scroll_offset, metrics);
        let mut rows = table_row_metrics
            .ok_or_else(|| {
                KucViewerError::ViewerMetrics(
                    "interactive table row metrics were not provided".to_string(),
                )
            })?
            .clone();
        rows.retain(|id, _| {
            provisional
                .nodes
                .iter()
                .any(|node| node.node_id.0 == *id && matches!(node.kind, ViewerNodeKind::Table))
        });
        ViewerNodePlanner::create_with_metrics_and_table_rows(
            input,
            output.scroll_offset,
            metrics,
            &rows,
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

    fn viewer_child(
        output: &PreviewOutput,
        node_plan: &ViewerNodePlan,
        config: &KucViewerConfig,
        table_row_metrics: Option<&BTreeMap<String, ViewerTableRowMetrics>>,
    ) -> Result<(UiNode, f32), KucViewerError> {
        if node_plan.nodes.is_empty() {
            return Ok((Text::new(EMPTY_VIEWER_TEXT).into(), 0.0));
        }
        let measured_metrics = if config.export_surface {
            None
        } else {
            Some(
                KucThemeBridge::viewer_node_plan_metrics(output.input.typography)
                    .map_err(KucViewerError::ViewerMetrics)?,
            )
        };
        let node_factory = Self::node_factory(
            output,
            config,
            Self::content_width(config.viewport.width, config),
            Self::media_content_width(config.viewport.width, config),
        )
        .viewer_node_plan_metrics(measured_metrics)
        .table_row_metrics(table_row_metrics.cloned().unwrap_or_default())
        .measured_body_line_height(if config.export_surface {
            KucThemeBridge::body_line_height(output.input.typography)
        } else {
            measured_metrics
                .ok_or_else(|| {
                    KucViewerError::ViewerMetrics(
                        "interactive viewer metrics were not provided".to_string(),
                    )
                })?
                .body_row_height()
        });
        let document_host = if config.export_surface {
            None
        } else {
            Some(
                KucThemeBridge::try_document_host(config.theme.clone(), output.input.typography)
                    .map_err(KucViewerError::ViewerMetrics)?,
            )
        };
        let mut column = Column::new();
        let mut cursor_y = 0.0;
        let mut added_height = 0.0;
        let linux_text_layout = cfg!(target_os = "linux") && !config.export_surface;
        let mut measured_spacers = 0.0f64;
        let measured_body_row = measured_metrics.map(|m| m.body_row_height());
        let display_body_row = KucThemeBridge::body_line_height(output.input.typography);
        let mut previous_one_line_body = false;
        for node in &node_plan.nodes {
            let original_gap = node.rect.y - cursor_y;
            let mut gap = original_gap;
            if linux_text_layout
                && previous_one_line_body
                && matches!(node.kind, ViewerNodeKind::Heading { .. })
                && let Some(planned_body_row) = measured_body_row
                && (gap - planned_body_row).abs() < 0.01
            {
                gap = display_body_row;
            }
            previous_one_line_body = matches!(node.kind, ViewerNodeKind::Paragraph)
                && measured_body_row.is_some_and(|h| (node.rect.height - h).abs() < 0.01);
            let projected_gap = if linux_text_layout && gap > 0.0 {
                let before = measured_spacers.round();
                measured_spacers += f64::from(gap);
                (measured_spacers.round() - before) as f32
            } else {
                gap
            };
            column = Self::append_gap_from_plan(column, projected_gap);
            let node_ui = node_factory.viewer_node(node);
            let node_ui =
                if !config.export_surface && matches!(node.kind, ViewerNodeKind::Heading { .. }) {
                    if node.text.trim().is_empty() {
                        node_ui
                    } else {
                        // 折り返しで自然高が計画高を超える場合も、後続ブロックとの重なりを防ぐ。
                        let area = UiTreeRenderArea {
                            x: 0,
                            y: 0,
                            width: Self::content_width(config.viewport.width, config) as usize,
                            height: u16::MAX as usize,
                            scroll_y: 0.0,
                        };
                        // node_factory は通常、計画高でTextを固定する。自然高の測定時だけ
                        // その制約を外し、実際の折返し行数をhostへ計算させる。
                        let natural_node = node_ui.clone().height(UiDimension::Auto);
                        let natural_height = document_host
                            .as_ref()
                            .ok_or_else(|| {
                                KucViewerError::ViewerMetrics(
                                    "interactive document host was not initialized".to_string(),
                                )
                            })?
                            .document_node_hits(&natural_node, area)
                            .iter()
                            .filter(|hit| hit.node_id.as_str() == node.node_id.0)
                            .map(|hit| hit.rect.height)
                            .max()
                            .ok_or_else(|| {
                                KucViewerError::ViewerMetrics(format!(
                                    "missing KUC document hit for heading node {}",
                                    node.node_id.0
                                ))
                            })?;
                        let natural_height = natural_height as f32;
                        let heading_row_height = measured_metrics
                            .ok_or_else(|| {
                                KucViewerError::ViewerMetrics(
                                "heading metrics were not provided for natural-height measurement"
                                    .to_string(),
                            )
                            })?
                            .heading_row_height(match &node.kind {
                                ViewerNodeKind::Heading { level } => *level,
                                _ => unreachable!("natural-height measurement is heading-only"),
                            });
                        if natural_height > heading_row_height * 1.5 {
                            let height = natural_height.max(node.rect.height);
                            added_height += height - node.rect.height;
                            let node_ui = node_ui.height(Self::logical_height(height));
                            UiNode::new(UiNodeKind::Stack, "")
                                .height(Self::logical_height(height))
                                .child(node_ui)
                        } else {
                            node_ui
                        }
                    }
                } else {
                    node_ui
                };
            let node_ui = if linux_text_layout
                && (matches!(node.kind, ViewerNodeKind::Rule)
                    || (matches!(node.kind, ViewerNodeKind::Paragraph)
                        && node_ui.kind() == UiNodeKind::Text
                        && !node.text.contains('\n')
                        && !node.spans.iter().any(|s| !s.link_target.is_empty())))
                && measured_body_row.is_some_and(|body| (node.rect.height - body).abs() < 0.01)
            {
                let projected = Self::logical_height(display_body_row);
                node_ui.height(projected)
            } else {
                node_ui
            };
            column = column.child(node_ui);
            cursor_y = node.rect.y + node.rect.height;
        }
        Ok((Self::viewer_content_node(column, config), added_height))
    }

    fn table_row_metrics(
        output: &PreviewOutput,
        config: &KucViewerConfig,
    ) -> Result<Option<BTreeMap<String, ViewerTableRowMetrics>>, KucViewerError> {
        if config.export_surface {
            return Ok(None);
        }
        let typography = output.input.typography;
        let body_height = KucThemeBridge::viewer_node_plan_metrics(typography)
            .map_err(KucViewerError::ViewerMetrics)?
            .body_row_height();
        let host = KucThemeBridge::try_document_host(
            katana_ui_core::theme::ThemeSnapshot::dark(),
            typography,
        )
        .map_err(KucViewerError::ViewerMetrics)?;
        let mut input = output.input.clone();
        input.viewport = config.viewport;
        let planner_metrics = KucThemeBridge::viewer_node_plan_metrics(typography)
            .map_err(KucViewerError::ViewerMetrics)?;
        let provisional =
            ViewerNodePlanner::create_with_metrics(&input, output.scroll_offset, planner_metrics);
        let mut measured = BTreeMap::new();
        for (table_id, projection) in ViewerTableProjection::from_input(&output.input) {
            let Some(node) = provisional.nodes.iter().find(|node| {
                node.node_id.0 == table_id && matches!(node.kind, ViewerNodeKind::Table)
            }) else {
                continue;
            };
            let content_width = node.rect.width.round().max(1.0) as u32;
            let widths = projection.column_widths(content_width);
            let mut row_heights = Vec::with_capacity(projection.rows.len());
            for (row_index, row) in projection.rows.iter().enumerate() {
                let mut max_cell_height = table_cell_height(body_height, 1);
                for (column_index, cell) in row.cells.iter().enumerate() {
                    let width = widths.get(column_index).copied().unwrap_or(1).max(1);
                    let appearance =
                        KucNodeFactory::table_text_appearance(typography, row_index == 0);
                    let lines = host.grid_cell_line_count(&cell.text, &appearance, width as usize);
                    let height = table_cell_height(body_height, lines);
                    max_cell_height = max_cell_height.max(height);
                }
                let row_height =
                    max_cell_height + TABLE_CELL_PAD_Y * (row.cells.len() as f32 + 1.0);
                row_heights.push(row_height);
            }
            let metrics = ViewerTableRowMetrics::try_new(&row_heights).ok_or_else(|| {
                KucViewerError::ViewerMetrics(format!("invalid measured table rows: {table_id}"))
            })?;
            measured.insert(table_id, metrics);
        }
        Ok(Some(measured))
    }

    fn fullscreen_diagram_child(
        config: &KucViewerConfig,
        output: &PreviewOutput,
        node_plan: &ViewerNodePlan,
    ) -> Option<UiNode> {
        let node = Self::fullscreen_diagram_node(config, node_plan)?;
        let viewport_width = Self::logical_extent(config.viewport.width);
        let viewport_height = Self::logical_extent(config.viewport.height);
        Some(
            Self::node_factory(output, config, viewport_width, viewport_width)
                .fullscreen_viewport_size(viewport_width, viewport_height)
                .viewer_node(node)
                .width(UiDimension::Px(
                    viewport_width.min(u32::from(u16::MAX)) as u16
                ))
                .height(UiDimension::Px(
                    viewport_height.min(u32::from(u16::MAX)) as u16
                )),
        )
    }

    fn fullscreen_diagram_node<'a>(
        config: &KucViewerConfig,
        node_plan: &'a ViewerNodePlan,
    ) -> Option<&'a ViewerNode> {
        let node_id = config
            .diagram_viewports
            .iter()
            .find_map(|(node_id, state)| state.fullscreen_open.then_some(node_id))?;
        node_plan.nodes.iter().find(|node| {
            node.node_id.0 == *node_id && matches!(node.kind, ViewerNodeKind::Diagram { .. })
        })
    }

    fn node_factory<'a>(
        output: &'a PreviewOutput,
        config: &'a KucViewerConfig,
        content_width: u32,
        media_max_width: u32,
    ) -> KucNodeFactory<'a> {
        KucNodeFactory::new(&output.input.artifacts, content_width)
            .table_projections(ViewerTableProjection::from_input(&output.input))
            .with_media_max_width(media_max_width)
            .typography(output.input.typography)
            .interaction(config.interaction.clone())
            .diagram_viewports(&config.diagram_viewports)
            .image_viewports(&config.image_viewports)
            .task_state_overrides(&config.task_state_overrides)
            .copied_code_node_ids(&config.copied_code_node_ids)
            .media_control_icons(&config.media_control_icons)
            .accordion_open_overrides(&config.accordion_open_overrides)
            .hovered_node_id(config.hovered_node_id.as_deref())
            .viewer_background(config.theme.color("background"))
            .table_backgrounds(
                config.theme.color("table-header-background"),
                config.theme.color("table-even-row-background"),
            )
            .export_surface(config.export_surface)
    }
}

#[cfg(test)]
mod tests {
    use super::{KucViewerAdapter, KucViewerConfig, table_cell_height};
    use katana_document_viewer::ViewerViewport;
    use katana_ui_core::theme::ThemeSnapshot;

    #[test]
    fn table_cell_height_snaps_single_lines_without_shortening_wrapped_text() {
        assert_eq!(table_cell_height(20.272, 1), 20.0);
        assert_eq!(table_cell_height(20.272, 3), 61.0);
        assert_eq!(table_cell_height(20.272, 100), 2028.0);
        assert_eq!(table_cell_height(21.0, 1), 21.0);
    }

    #[test]
    fn preview_content_and_media_width_split_matches_katana_preview_contract() {
        let config = KucViewerConfig::new(
            "preview",
            ViewerViewport {
                width: 1280.0,
                height: 720.0,
            },
        );

        assert_eq!(1280, KucViewerAdapter::content_width(1280.0, &config));
        assert_eq!(1280, KucViewerAdapter::media_content_width(1280.0, &config));
        assert_eq!(0, KucViewerAdapter::padding_horizontal(&config));
        assert_eq!(0, KucViewerAdapter::padding_right(&config));
    }

    #[test]
    fn interactive_content_roi_has_no_internal_top_padding() {
        let light = KucViewerConfig::new(
            "preview-light",
            ViewerViewport {
                width: 1280.0,
                height: 720.0,
            },
        );
        let dark = KucViewerConfig::new(
            "preview-dark",
            ViewerViewport {
                width: 1280.0,
                height: 720.0,
            },
        )
        .theme(ThemeSnapshot::dark());

        assert_eq!(0, KucViewerAdapter::padding_top(&light));
        assert_eq!(0, KucViewerAdapter::padding_top(&dark));
    }

    #[test]
    fn export_content_width_keeps_document_page_padding() {
        let mut config = KucViewerConfig::new(
            "export",
            ViewerViewport {
                width: 1280.0,
                height: 720.0,
            },
        );
        config.export_surface = true;

        assert_eq!(1168, KucViewerAdapter::content_width(1280.0, &config));
        assert_eq!(56, KucViewerAdapter::padding_top(&config));
        assert_eq!(56, KucViewerAdapter::padding_right(&config));
    }
}
