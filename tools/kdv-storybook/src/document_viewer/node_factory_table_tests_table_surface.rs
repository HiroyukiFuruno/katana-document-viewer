use super::super::node_factory_tests_support::viewer_node;
use super::KucNodeFactory;
use super::table_projection::{table_cell, table_projection};
use crate::Canvas;
use crate::preview_theme_bridge::KucThemeBridge;
use katana_document_viewer::{
    ViewerInteractionConfig, ViewerNodeKind, ViewerTableAlignment, ViewerTableRowProjection,
    ViewerTypographyConfig,
};
use katana_ui_core::render_model::{UiNode, UiNodeKind};
use katana_ui_core::theme::ThemeSnapshot;
use katana_ui_core_storybook::UiTreeRenderArea;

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
