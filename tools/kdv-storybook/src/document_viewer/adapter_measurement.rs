use super::{
    BTreeMap, KucNodeFactory, KucThemeBridge, KucViewerAdapter, KucViewerConfig, KucViewerError,
    PreviewOutput, TABLE_CELL_PAD_Y, UiDimension, UiNode, ViewerNode, ViewerNodeKind,
    ViewerNodePlan, ViewerNodePlanner, ViewerTableProjection, ViewerTableRowMetrics,
    table_cell_height,
};

impl KucViewerAdapter {
    pub(super) fn table_row_metrics(
        output: &PreviewOutput,
        config: &KucViewerConfig,
        hosts: &mut super::MeasurementHosts,
    ) -> Result<Option<BTreeMap<String, ViewerTableRowMetrics>>, KucViewerError> {
        if config.export_surface {
            return Ok(None);
        }
        let typography = output.input.typography;
        let planner_metrics = KucThemeBridge::viewer_node_plan_metrics(typography)
            .map_err(KucViewerError::ViewerMetrics)?;
        let body_height = planner_metrics.body_row_height();
        let projections = ViewerTableProjection::from_input(&output.input);
        if projections.is_empty() {
            return Ok(Some(BTreeMap::new()));
        }
        let host = hosts.get(
            &katana_ui_core::theme::ThemeSnapshot::dark(),
            KucThemeBridge::try_document_typography(typography)
                .map_err(KucViewerError::ViewerMetrics)?,
        );
        let mut input = output.input.clone();
        input.viewport = config.viewport;
        let provisional =
            ViewerNodePlanner::create_with_metrics(&input, output.scroll_offset, planner_metrics);
        let mut measured = BTreeMap::new();
        for (table_id, projection) in projections {
            let Some(node) = provisional.nodes.iter().find(|node| {
                node.node_id.0 == table_id && matches!(node.kind, ViewerNodeKind::Table)
            }) else {
                continue;
            };
            let content_width = node.rect.width.round().max(1.0) as u32;
            let widths = projection.column_widths(content_width);
            let mut remainder = 0.0_f64;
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
                if cfg!(target_os = "windows") && max_cell_height == body_height.round() {
                    // 単行セルごとの丸め誤差だけを次の行へ繰り越す。折り返したセルは切り詰めない。
                    remainder += f64::from(body_height - body_height.round());
                    let correction = remainder.round();
                    max_cell_height += correction as f32;
                    remainder -= correction;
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

    pub(super) fn fullscreen_diagram_child(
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

    pub(super) fn fullscreen_diagram_node<'a>(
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

    pub(super) fn node_factory<'a>(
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
