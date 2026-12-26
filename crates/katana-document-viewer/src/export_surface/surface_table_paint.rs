use crate::export_surface_span::SurfaceTextSpan;
use katana_markdown_model::TableAlignment;

#[derive(Clone)]
pub(crate) struct SurfaceTableCellPaint<'a> {
    pub(crate) spans: &'a [SurfaceTextSpan],
    pub(crate) alignment: TableAlignment,
    pub(crate) row_index: usize,
    pub(crate) x: u32,
    pub(crate) y: u32,
    pub(crate) width: u32,
    pub(crate) row_height: u32,
    pub(crate) table_font_size: f32,
    pub(crate) table_line_height: u32,
}
