use super::{
    BTreeMap, Column, EMPTY_VIEWER_TEXT, KucThemeBridge, KucViewerAdapter, KucViewerConfig,
    KucViewerError, PreviewOutput, Text, UiDimension, UiNode, UiNodeKind, UiTreeRenderArea,
    ViewerNodeKind, ViewerNodePlan, ViewerTableRowMetrics,
};

impl KucViewerAdapter {
    pub(super) fn viewer_child(
        output: &PreviewOutput,
        node_plan: &ViewerNodePlan,
        config: &KucViewerConfig,
        table_row_metrics: Option<&BTreeMap<String, ViewerTableRowMetrics>>,
        hosts: &mut super::MeasurementHosts,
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
                hosts.get(
                    &config.theme,
                    KucThemeBridge::try_document_typography(output.input.typography)
                        .map_err(KucViewerError::ViewerMetrics)?,
                ),
            )
        };
        let node_factory = node_factory.with_list_host(document_host);
        let mut column = Column::new();
        let mut cursor_y = 0.0;
        let mut added_height = 0.0;
        let linux_text_layout = cfg!(target_os = "linux") && !config.export_surface;
        let mut measured_spacers = 0.0f64;
        let measured_body_row = measured_metrics.map(|m| m.body_row_height());
        let display_body_row = KucThemeBridge::body_line_height(output.input.typography);
        let mut previous_one_line_body = false;
        let mut heading_offset = 0.0;
        let mut heading_run_end = 0;
        for (index, node) in node_plan.nodes.iter().enumerate() {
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
            if linux_text_layout {
                // Linux の表見出しは後ろの行間から半角分を前に移す。
                // 見出しが連続する場合はまとめて動かし、表の位置と全体の高さを保つ。
                let offset = if index < heading_run_end {
                    heading_offset
                } else if matches!(node.kind, ViewerNodeKind::Heading { .. }) {
                    let nodes = &node_plan.nodes;
                    heading_run_end = index
                        + nodes[index..]
                            .iter()
                            .take_while(|n| matches!(n.kind, ViewerNodeKind::Heading { .. }))
                            .count();
                    if let Some(table) = nodes.get(heading_run_end)
                        && matches!(table.kind, ViewerNodeKind::Table)
                    {
                        let last = &nodes[heading_run_end - 1].rect;
                        let available = (table.rect.y - last.y - last.height).max(0.0);
                        available.min(f32::from(output.input.typography.preview_font_size) * 0.5)
                    } else {
                        0.0
                    }
                } else {
                    0.0
                };
                gap += offset - heading_offset;
                heading_offset = offset;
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
            if let Some(error) = node_factory.take_measurement_error() {
                return Err(KucViewerError::ViewerMetrics(error));
            }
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
}
