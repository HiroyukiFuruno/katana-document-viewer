use super::{
    SurfaceTableLayout, SurfaceTableSpanLines, TABLE_LINE_HEIGHT, TABLE_ROW_HEIGHT,
    TABLE_ROW_VERTICAL_PADDING, scale_u32,
};
use crate::export_surface_helpers::SURFACE_CONTENT_WIDTH;
use crate::export_surface_line::SurfaceTypographyConfig;
use crate::export_surface_span::{SurfaceInlineSpans, SurfaceTextSpan};
use crate::export_surface_text::SurfaceTextParser;
use crate::theme::KdvThemeSnapshot;
use katana_markdown_model::{TableAlignment, TableNode, TableRow};

pub(super) const ASCII_CELL_CHAR_WIDTH: u32 = 12;
pub(super) const WIDE_CELL_CHAR_WIDTH: u32 = 22;
pub(super) const TABLE_MIN_CELL_CHARS: usize = 8;
pub(crate) struct SurfaceTableBlock {
    rows: Vec<Vec<String>>,
    cell_spans: Vec<Vec<Vec<SurfaceTextSpan>>>,
    alignments: Vec<TableAlignment>,
    typography: SurfaceTypographyConfig,
}

impl SurfaceTableBlock {
    #[cfg(test)]
    pub(crate) fn new(table: &TableNode) -> Self {
        Self::new_with_theme(table, &KdvThemeSnapshot::katana_light())
    }

    pub(crate) fn new_with_theme(table: &TableNode, theme: &KdvThemeSnapshot) -> Self {
        Self {
            rows: table
                .rows
                .iter()
                .filter(|row| !SurfaceTableLayout::is_separator_row(row))
                .map(Self::row_texts)
                .collect(),
            cell_spans: table
                .rows
                .iter()
                .filter(|row| !SurfaceTableLayout::is_separator_row(row))
                .map(|row| Self::row_spans(row, theme))
                .collect(),
            alignments: table.alignments.clone(),
            typography: SurfaceTypographyConfig::default(),
        }
    }

    fn row_texts(row: &TableRow) -> Vec<String> {
        row.cells
            .iter()
            .map(|cell| SurfaceTextParser::inline_markdown_text(&cell.text))
            .collect()
    }

    fn row_spans(row: &TableRow, theme: &KdvThemeSnapshot) -> Vec<Vec<SurfaceTextSpan>> {
        row.cells
            .iter()
            .map(|cell| SurfaceInlineSpans::from_markdown(&cell.text, theme))
            .collect()
    }

    pub(crate) fn height(&self) -> u32 {
        self.height_for_width(SURFACE_CONTENT_WIDTH)
    }

    pub(crate) fn height_for_width(&self, row_width: u32) -> u32 {
        let column_widths = self.column_widths_for_width(row_width);
        self.rows
            .iter()
            .enumerate()
            .map(|(index, _)| self.row_height_with_widths(index, &column_widths))
            .sum()
    }

    pub(crate) fn column_count(&self) -> usize {
        self.rows.iter().map(Vec::len).max().unwrap_or(1)
    }

    pub(crate) fn alignment(&self, index: usize) -> TableAlignment {
        self.alignments
            .get(index)
            .cloned()
            .unwrap_or(TableAlignment::Unspecified)
    }

    pub(crate) fn text(&self) -> String {
        self.rows
            .iter()
            .map(|row| row.join("  "))
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[cfg(test)]
    pub(crate) fn row_height(&self, row_index: usize, column_width: u32) -> u32 {
        self.row_height_with_widths(row_index, &vec![column_width; self.column_count().max(1)])
    }

    pub(crate) fn row_height_with_widths(&self, row_index: usize, column_widths: &[u32]) -> u32 {
        let line_count = self.row_line_count(row_index, column_widths);
        let dynamic_height =
            line_count as u32 * self.line_height() + TABLE_ROW_VERTICAL_PADDING * 2;
        dynamic_height.max(TABLE_ROW_HEIGHT)
    }

    pub(super) fn row_line_count(&self, row_index: usize, column_widths: &[u32]) -> usize {
        self.rows
            .get(row_index)
            .map(|row| {
                row.iter()
                    .enumerate()
                    .map(|(index, _cell)| {
                        let width = column_widths.get(index).copied().unwrap_or(0);
                        self.cell_span_line_count(row_index, index, width)
                    })
                    .max()
                    .unwrap_or(1)
            })
            .unwrap_or(1)
    }

    pub(crate) fn rows(&self) -> &Vec<Vec<String>> {
        &self.rows
    }

    pub(crate) fn cell_spans(&self, row_index: usize, column_index: usize) -> &[SurfaceTextSpan] {
        self.cell_spans
            .get(row_index)
            .and_then(|row| row.get(column_index))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub(crate) fn cell_span_lines(
        &self,
        row_index: usize,
        column_index: usize,
        width: u32,
    ) -> Vec<Vec<SurfaceTextSpan>> {
        let spans = self.cell_spans(row_index, column_index).to_vec();
        if spans.is_empty() {
            return vec![vec![SurfaceTextSpan::plain(String::new())]];
        }
        Self::wrap_cell_spans(spans, width)
    }

    pub(crate) fn wrap_cell_spans(
        spans: Vec<SurfaceTextSpan>,
        width: u32,
    ) -> Vec<Vec<SurfaceTextSpan>> {
        SurfaceTableSpanLines::wrap(spans, SurfaceTableLayout::cell_max_chars(width))
    }

    pub(crate) fn cell_span_line_count(
        &self,
        row_index: usize,
        column_index: usize,
        width: u32,
    ) -> usize {
        self.cell_span_lines(row_index, column_index, width).len()
    }

    pub(crate) fn cell_line_text(spans: &[SurfaceTextSpan]) -> String {
        spans
            .iter()
            .map(|span| span.text.as_str())
            .collect::<Vec<_>>()
            .join("")
    }

    pub(crate) fn line_height(&self) -> u32 {
        scale_u32(TABLE_LINE_HEIGHT, self.typography.code_scale())
    }

    pub(crate) fn font_size(&self) -> f32 {
        22.0 * self.typography.code_scale()
    }

    pub(crate) fn apply_typography(&mut self, typography: SurfaceTypographyConfig) {
        self.typography = typography;
    }

    pub(crate) fn column_widths_for_width(&self, row_width: u32) -> Vec<u32> {
        let column_count = self.column_count().max(1);
        vec![row_width / column_count as u32; column_count]
    }
}
