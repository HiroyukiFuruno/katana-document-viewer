use super::KucNodeFactory;
use super::node_factory_tests_support::viewer_node;
use crate::Canvas;
use crate::preview_theme_bridge::KucThemeBridge;
use katana_document_viewer::{
    ViewerInteractionConfig, ViewerNodeKind, ViewerTableAlignment, ViewerTableCellProjection,
    ViewerTableProjection, ViewerTableRowProjection, ViewerTableVerticalAlignment,
    ViewerTypographyConfig,
};
use katana_markdown_model::RawSnippet;
use katana_ui_core::molecule::{GridHorizontalAlignment, GridVerticalAlignment};
use katana_ui_core::render_model::{UiDimension, UiNode, UiNodeKind};
use katana_ui_core::theme::ThemeSnapshot;
use katana_ui_core_storybook::UiTreeRenderArea;

#[test]
fn table_node_preserves_rows_cells_alignment_wrapping_and_geometry()
-> Result<(), Box<dyn std::error::Error>> {
    let mut node = viewer_node(
        ViewerNodeKind::Table,
        "flattened text must not rebuild table cells",
    );
    node.source.raw = RawSnippet::new("| mismatched | source |");
    let projection = table_projection();
    node.rect.height = projection
        .row_heights(296, Default::default())
        .into_iter()
        .sum::<u32>() as f32;
    node.rect.width = 296.0;
    node.rect.x = 12.0;
    let factory = KucNodeFactory::new(&[], 320).with_table_projection(&node.node_id.0, projection);

    let rendered = factory.viewer_node(&node);

    assert_eq!(UiNodeKind::Row, rendered.kind());
    assert_eq!(UiDimension::Px(296), rendered.props().common.width);
    assert_eq!(UiDimension::Px(12), rendered.props().common.margin.left);
    assert_eq!(
        UiDimension::Px(node.rect.height as u16),
        rendered.props().common.height
    );
    let grid_node = &rendered.children()[0];
    assert_eq!(UiNodeKind::Grid, grid_node.kind());
    let grid = &grid_node.props().grid;
    assert_eq!(2, grid.row_count);
    assert_eq!(3, grid.column_count);
    assert_eq!(6, grid.cells.len());
    assert_eq!(296, grid.total_width);
    assert_eq!(node.rect.height as u32, grid.total_height);
    assert_eq!("Left", grid.cells[0].text);
    assert_eq!(
        GridHorizontalAlignment::Left,
        grid.cells[0].appearance.horizontal_alignment
    );
    assert_eq!(
        GridHorizontalAlignment::Center,
        grid.cells[1].appearance.horizontal_alignment
    );
    assert_eq!(
        GridHorizontalAlignment::Right,
        grid.cells[2].appearance.horizontal_alignment
    );
    assert_eq!(
        GridVerticalAlignment::Center,
        grid.cells[4].appearance.vertical_alignment
    );
    assert!(grid.cells.iter().all(|cell| cell.appearance.wrap_text));
    assert!(grid.cells[..3].iter().all(|cell| cell.appearance.bold));
    assert!(grid.cells[3..].iter().all(|cell| !cell.appearance.bold));
    assert!(
        grid.cells
            .iter()
            .all(|cell| cell.row_span == 1 && cell.column_span == 1)
    );
    Ok(())
}

#[test]
fn hovered_table_keeps_the_rendered_left_edge_of_the_normal_table() {
    let mut node = viewer_node(ViewerNodeKind::Table, "hovered table");
    let projection = table_projection();
    node.rect.height = projection
        .row_heights(296, Default::default())
        .into_iter()
        .sum::<u32>() as f32;
    node.rect.width = 296.0;
    node.rect.x = 12.0;
    let normal =
        KucNodeFactory::new(&[], 320).with_table_projection(&node.node_id.0, projection.clone());
    let hovered = KucNodeFactory::new(&[], 320)
        .with_table_projection(&node.node_id.0, projection)
        .interaction(ViewerInteractionConfig {
            hover_highlight_enabled: true,
            selection_enabled: false,
            image_controls_enabled: false,
            diagram_controls_enabled: false,
            code_controls_enabled: false,
        })
        .hovered_node_id(Some(node.node_id.0.as_str()));
    let normal = UiNode::new(UiNodeKind::Column, "normal").child(normal.viewer_node(&node));
    let hovered = UiNode::new(UiNodeKind::Column, "hovered").child(hovered.viewer_node(&node));
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 320,
        height: node.rect.height as usize + 16,
        scroll_y: 0.0,
    };
    let host =
        KucThemeBridge::document_host(ThemeSnapshot::light(), ViewerTypographyConfig::default());
    let mut normal_canvas = Canvas::new(area.width, area.height, 0xff_ff_ff);
    let mut hovered_canvas = Canvas::new(area.width, area.height, 0xff_ff_ff);
    host.render(&mut normal_canvas, &normal, area);
    host.render(&mut hovered_canvas, &hovered, area);
    // 字形のない水平走査線で、左右端と内部の縦罫線をまとめて比較する。
    let border_positions = |canvas: &Canvas| {
        let row = &canvas.pixels()[4 * area.width..5 * area.width];
        let border = row[12];
        row.iter()
            .enumerate()
            .filter_map(|(x, &color)| (color == border).then_some(x))
            .collect::<Vec<_>>()
    };
    let normal_borders = border_positions(&normal_canvas);
    assert_eq!(normal_borders.first(), Some(&12));
    assert_eq!(normal_borders.last(), Some(&307));
    assert_eq!(border_positions(&hovered_canvas), normal_borders);
}

#[test]
fn table_grid_uses_theme_header_and_even_row_backgrounds() {
    let mut projection = table_projection();
    projection.rows.push(ViewerTableRowProjection {
        cells: vec![
            table_cell("third", ViewerTableAlignment::Left),
            table_cell("row", ViewerTableAlignment::Center),
            table_cell("value", ViewerTableAlignment::Right),
        ],
    });
    let mut node = viewer_node(ViewerNodeKind::Table, "themed table");
    node.rect.width = 296.0;
    node.rect.height = projection
        .row_heights(296, Default::default())
        .iter()
        .sum::<u32>() as f32;
    let rendered = KucNodeFactory::new(&[], 296)
        .table_backgrounds(Some([32, 45, 57, 255]), Some([31, 35, 39, 255]))
        .with_table_projection(&node.node_id.0, projection)
        .viewer_node(&node);
    let cells = &rendered.children()[0].props().grid.cells;
    assert_eq!(Some("#202d39"), cells[0].appearance.fill_color.as_deref());
    assert_eq!(None, cells[3].appearance.fill_color.as_deref());
    assert_eq!(Some("#1f2327"), cells[6].appearance.fill_color.as_deref());
    let height = node.rect.height as usize;
    let mut canvas = Canvas::new(296, height, 0x1e1e1e);
    let host =
        KucThemeBridge::document_host(ThemeSnapshot::dark(), ViewerTypographyConfig::default());
    host.render(
        &mut canvas,
        &rendered,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 296,
            height,
            scroll_y: 0.0,
        },
    );
    assert!(
        canvas
            .pixels()
            .iter()
            .any(|pixel| pixel & 0x00ff_ffff == 0x202d39)
    );
    assert!(
        canvas
            .pixels()
            .iter()
            .any(|pixel| pixel & 0x00ff_ffff == 0x1f2327)
    );
}

#[test]
fn table_grid_ignores_missing_and_transparent_theme_backgrounds() {
    let mut projection = table_projection();
    projection.rows.push(projection.rows[1].clone());
    let mut node = viewer_node(ViewerNodeKind::Table, "transparent table");
    node.rect.width = 296.0;
    node.rect.height = projection
        .row_heights(296, Default::default())
        .iter()
        .sum::<u32>() as f32;
    let rendered = KucNodeFactory::new(&[], 296)
        .table_backgrounds(None, Some([1, 2, 3, 0]))
        .with_table_projection(&node.node_id.0, projection)
        .viewer_node(&node);
    assert!(
        rendered.children()[0]
            .props()
            .grid
            .cells
            .iter()
            .all(|cell| cell.appearance.fill_color.is_none())
    );
}

fn table_projection() -> ViewerTableProjection {
    ViewerTableProjection {
        rows: vec![
            ViewerTableRowProjection {
                cells: vec![
                    table_cell("Left", ViewerTableAlignment::Left),
                    table_cell("Center", ViewerTableAlignment::Center),
                    table_cell("Right", ViewerTableAlignment::Right),
                ],
            },
            ViewerTableRowProjection {
                cells: vec![
                    table_cell("A", ViewerTableAlignment::Left),
                    table_cell("long long long", ViewerTableAlignment::Center),
                    table_cell("C", ViewerTableAlignment::Right),
                ],
            },
        ],
        column_count: 3,
    }
}

fn table_cell(text: &str, alignment: ViewerTableAlignment) -> ViewerTableCellProjection {
    ViewerTableCellProjection {
        text: text.to_owned(),
        alignment,
        vertical_alignment: ViewerTableVerticalAlignment::Center,
        row_span: 1,
        column_span: 1,
    }
}

#[test]
fn table_projection_cell_merges_become_kuc_grid_spans() {
    let projection = ViewerTableProjection {
        rows: vec![ViewerTableRowProjection {
            cells: vec![ViewerTableCellProjection {
                text: "merged".to_owned(),
                alignment: ViewerTableAlignment::Center,
                vertical_alignment: ViewerTableVerticalAlignment::Center,
                row_span: 2,
                column_span: 3,
            }],
        }],
        column_count: 3,
    };

    let spans = super::super::table::table_grid_spans(&projection);
    assert_eq!(1, spans.len());
    assert_eq!(2, spans[0].row_span);
    assert_eq!(3, spans[0].column_span);
}
