use super::super::node_factory_tests_support::viewer_node;
use super::KucNodeFactory;
use crate::Canvas;
use crate::preview_theme_bridge::KucThemeBridge;
use katana_document_viewer::{
    ViewerNodeKind, ViewerTableAlignment, ViewerTableCellProjection, ViewerTableProjection,
    ViewerTableRowProjection, ViewerTableVerticalAlignment, ViewerTypographyConfig,
};
use katana_ui_core::theme::ThemeSnapshot;
use katana_ui_core_storybook::UiTreeRenderArea;

pub(super) fn table_projection() -> ViewerTableProjection {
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
pub(super) fn table_cell(text: &str, alignment: ViewerTableAlignment) -> ViewerTableCellProjection {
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

    let spans = crate::document_viewer::node_factory::table::table_grid_spans(&projection);
    assert_eq!(1, spans.len());
    assert_eq!(2, spans[0].row_span);
    assert_eq!(3, spans[0].column_span);
}
#[test]
fn table_factory_long_cell_raster_probe_distinguishes_wrapped_second_line()
-> Result<(), Box<dyn std::error::Error>> {
    let long = "This text is a very long line to verify if horizontal scrolling and word wrapping are working correctly. ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789 repeated many times over. ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let projection = ViewerTableProjection {
        rows: vec![
            ViewerTableRowProjection {
                cells: vec![
                    table_cell("Short", ViewerTableAlignment::Left),
                    table_cell("Long Column Test", ViewerTableAlignment::Left),
                    table_cell("Short", ViewerTableAlignment::Left),
                ],
            },
            ViewerTableRowProjection {
                cells: vec![
                    table_cell("ID", ViewerTableAlignment::Left),
                    table_cell(long, ViewerTableAlignment::Left),
                    table_cell("Notes", ViewerTableAlignment::Left),
                ],
            },
        ],
        column_count: 3,
    };
    let typography = ViewerTypographyConfig {
        preview_font_size: 14,
    };
    let widths = projection.column_widths(748);
    let row_heights = projection.row_heights(748, typography);
    let mut node = viewer_node(ViewerNodeKind::Table, "5.5 table raster probe");
    node.rect.width = 748.0;
    node.rect.height = row_heights.iter().sum::<u32>() as f32;
    let rendered = KucNodeFactory::new(&[], 748)
        .typography(typography)
        .with_table_projection(&node.node_id.0, projection)
        .viewer_node(&node);
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 748,
        height: node.rect.height as usize,
        scroll_y: 0.0,
    };
    let host = KucThemeBridge::document_host(ThemeSnapshot::light(), typography);
    let mut canvas = Canvas::new(area.width, area.height, 0xffffff);
    host.render(&mut canvas, &rendered, area);
    let second_row_y = row_heights[0] as usize;
    let second_row_end = second_row_y.saturating_add(row_heights[1] as usize);
    let middle_x = widths[0] as usize;
    let middle_end = middle_x.saturating_add(widths[1] as usize);
    let pixels = canvas.pixels();
    let canvas_width = canvas.width();
    let interior_x = middle_x.saturating_add(8)..middle_end.saturating_sub(8);
    let dark_pixels_in_row = |y: usize| {
        interior_x
            .clone()
            .map(|x| pixels[y * canvas_width + x])
            .filter(|pixel| *pixel & 0x00ff_ffff < 0x00d0_d0d0)
            .count()
    };
    // Determine the first text ink band from the actual raster rather than
    // using a fixed y offset. This excludes antialiased tails of line one and
    // the horizontal border, while retaining later wrapped bands.
    let first_ink_y = (second_row_y.saturating_add(4)..second_row_end.saturating_sub(4))
        .find(|y| dark_pixels_in_row(*y) > 0);
    let mut first_band_end = first_ink_y.unwrap_or(second_row_y);
    if let Some(first_ink_y) = first_ink_y {
        let mut gap = 0usize;
        for y in first_ink_y.saturating_add(1)..second_row_end.saturating_sub(4) {
            if dark_pixels_in_row(y) > 0 {
                first_band_end = y;
                gap = 0;
            } else {
                gap = gap.saturating_add(1);
                if gap > 2 {
                    break;
                }
            }
        }
    }
    let lower_line_pixels = (first_band_end.saturating_add(3)..second_row_end.saturating_sub(4))
        .map(dark_pixels_in_row)
        .sum::<usize>();
    eprintln!(
        "table factory raster wrap probe: widths={widths:?}, row_heights={row_heights:?}, first_ink_y={first_ink_y:?}, first_band_end={first_band_end}, second_row_lower_line_pixels={lower_line_pixels}"
    );
    assert!(row_heights[1] > row_heights[0]);
    // A wrapped GenericGrid cell must paint text below its first line. A zero
    // count is the diagnostic signature of the pre-wrap raster path.
    assert!(
        lower_line_pixels > 0,
        "long GenericGrid cell painted no second-line pixels; wrap_text is not active"
    );
    Ok(())
}
