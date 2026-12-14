use super::KucNodeFactory;
use katana_document_viewer::{
    ViewerNode, ViewerTableAlignment, ViewerTableProjection, ViewerTableVerticalAlignment,
    ViewerTypographyConfig,
};
use katana_ui_core::molecule::{
    GenericGrid, GridCellAppearance, GridCellContent, GridCellSpan, GridCoordinate,
    GridHorizontalAlignment, GridTrackSizeProvider, GridVerticalAlignment, GridViewport,
};
use katana_ui_core::render_model::{
    UiDimension, UiEdgeInsets, UiGridWrapMode, UiNode, UiNodeKind, UiTextProps,
};

impl KucNodeFactory<'_> {
    pub(crate) fn table_text_appearance(
        typography: ViewerTypographyConfig,
        bold: bool,
    ) -> GridCellAppearance {
        GridCellAppearance {
            font_size_px: typography.preview_font_size,
            bold,
            wrap_text: true,
            wrap_mode: UiGridWrapMode::Grapheme,
            font_role: "document-body".to_owned(),
            ..GridCellAppearance::default()
        }
    }

    pub(super) fn table_node(&self, node: &ViewerNode) -> UiNode {
        let Some(projection) = self.table_projections.get(&node.node_id.0) else {
            return self.text_node(node);
        };
        // interactive preview の左右12px余白は planner が所有するため、planner の幅を使う。
        // raw viewport 幅へ戻すと table だけ余白を失い、他の node と geometry がずれる。
        let content_width = node.rect.width.round().max(1.0) as u32;
        let row_heights = self
            .table_row_metrics
            .get(&node.node_id.0)
            .map(|metrics| metrics.rounded_heights().to_vec())
            .unwrap_or_else(|| projection.row_heights(content_width, self.typography));
        let column_widths = projection.column_widths(content_width);
        let total_height = row_heights.iter().copied().sum::<u32>().max(1);
        let cells = projection
            .rows
            .iter()
            .enumerate()
            .flat_map(|(row_index, row)| {
                row.cells
                    .iter()
                    .enumerate()
                    .map(move |(column_index, cell)| {
                        GridCellContent::new(
                            GridCoordinate::new(row_index, column_index),
                            cell.text.clone(),
                        )
                        .appearance(GridCellAppearance {
                            fill_color: if row_index == 0 {
                                self.table_backgrounds[0].clone()
                            } else if row_index % 2 == 0 {
                                self.table_backgrounds[1].clone()
                            } else {
                                None
                            },
                            horizontal_alignment: grid_alignment(cell.alignment),
                            vertical_alignment: grid_vertical_alignment(cell.vertical_alignment),
                            ..Self::table_text_appearance(self.typography, row_index == 0)
                        })
                    })
            })
            .collect();
        let grid = GenericGrid::new(
            &Self::text_label(node),
            projection.rows.len(),
            projection.column_count,
        )
        .row_tracks(GridTrackSizeProvider::Variable {
            sizes: row_heights,
            fallback_size: 1,
        })
        .column_tracks(GridTrackSizeProvider::Variable {
            sizes: column_widths,
            fallback_size: 1,
        })
        .viewport(GridViewport::new(content_width, total_height))
        .overscan(projection.rows.len(), projection.column_count)
        .show_grid_lines(true);
        let grid = match grid.with_cell_spans(table_grid_spans(projection)) {
            Ok(grid) => grid,
            Err(_) => return self.text_node(node),
        };
        match grid.with_visible_cells(cells) {
            Ok(grid) => UiNode::new(UiNodeKind::Row, Self::text_label(node))
                .child(
                    UiNode::from(grid)
                        .height(UiDimension::Px(total_height.min(u32::from(u16::MAX)) as u16)),
                )
                .margin(UiEdgeInsets {
                    left: UiDimension::Px(node.rect.x.round().max(0.0) as u16),
                    ..UiEdgeInsets::default()
                })
                .font_role(self.font_role_for_node(node))
                .text(UiTextProps {
                    role: self.text_role_for_node(node).to_owned(),
                    ..UiTextProps::default()
                }),
            Err(_) => self.text_node(node),
        }
    }
}

pub(super) fn table_grid_spans(projection: &ViewerTableProjection) -> Vec<GridCellSpan> {
    projection
        .rows
        .iter()
        .enumerate()
        .flat_map(|(row, cells)| {
            cells
                .cells
                .iter()
                .enumerate()
                .filter_map(move |(column, cell)| {
                    (cell.row_span > 1 || cell.column_span > 1).then_some(GridCellSpan::new(
                        GridCoordinate::new(row, column),
                        cell.row_span,
                        cell.column_span,
                    ))
                })
        })
        .collect()
}

const fn grid_alignment(value: ViewerTableAlignment) -> GridHorizontalAlignment {
    match value {
        ViewerTableAlignment::Left => GridHorizontalAlignment::Left,
        ViewerTableAlignment::Center => GridHorizontalAlignment::Center,
        ViewerTableAlignment::Right => GridHorizontalAlignment::Right,
        ViewerTableAlignment::Unspecified => GridHorizontalAlignment::General,
    }
}

const fn grid_vertical_alignment(value: ViewerTableVerticalAlignment) -> GridVerticalAlignment {
    match value {
        ViewerTableVerticalAlignment::Top => GridVerticalAlignment::Top,
        ViewerTableVerticalAlignment::Center => GridVerticalAlignment::Center,
        ViewerTableVerticalAlignment::Bottom => GridVerticalAlignment::Bottom,
        ViewerTableVerticalAlignment::Unspecified => GridVerticalAlignment::Bottom,
    }
}
