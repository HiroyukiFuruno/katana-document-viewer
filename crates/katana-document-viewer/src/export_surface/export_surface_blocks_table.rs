use super::{TABLE_CELL_PADDING, TABLE_LINE_HEIGHT, TABLE_ROW_HEIGHT, TABLE_ROW_VERTICAL_PADDING};

#[path = "surface_table_block.rs"]
mod block;
#[path = "surface_table_layout.rs"]
mod layout;
#[path = "surface_table_paint.rs"]
mod paint;
#[cfg(test)]
#[path = "surface_table_tests.rs"]
mod tests;

pub(crate) use block::SurfaceTableBlock;
use block::{ASCII_CELL_CHAR_WIDTH, TABLE_MIN_CELL_CHARS, WIDE_CELL_CHAR_WIDTH};
pub(crate) use layout::SurfaceTableLayout;
pub(crate) use layout::SurfaceTableSpanLines;
use layout::scale_u32;
pub(crate) use paint::SurfaceTableCellPaint;
