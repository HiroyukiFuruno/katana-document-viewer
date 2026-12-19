use super::super::node_factory_tests_support::viewer_node;
use super::KucNodeFactory;
use super::table_projection::table_projection;
use katana_document_viewer::ViewerNodeKind;
use katana_markdown_model::RawSnippet;
use katana_ui_core::molecule::{GridHorizontalAlignment, GridVerticalAlignment};
use katana_ui_core::render_model::{UiDimension, UiNodeKind};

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
