use super::{
    ASCII_CELL_CHAR_WIDTH, TABLE_CELL_PADDING, TABLE_MIN_CELL_CHARS, WIDE_CELL_CHAR_WIDTH,
};
use crate::export_surface_span::SurfaceTextSpan;
use katana_markdown_model::{TableAlignment, TableNode, TableRow};

pub(crate) struct SurfaceTableLayout;

impl SurfaceTableLayout {
    pub(crate) fn is_separator_row(row: &TableRow) -> bool {
        row.cells.iter().all(|cell| {
            let trimmed = cell.text.trim();
            !trimmed.is_empty()
                && trimmed
                    .chars()
                    .all(|character| matches!(character, '-' | ':'))
        })
    }

    pub(crate) fn has_contract(table: &TableNode) -> bool {
        table.rows.get(1).is_some_and(Self::is_separator_row) && table.rows.len() >= 2
    }

    pub(crate) fn cell_text_x(cell: &str, alignment: &TableAlignment, x: u32, width: u32) -> u32 {
        let content_width = width.saturating_sub(TABLE_CELL_PADDING * 2);
        let text_width = Self::estimated_cell_text_width(cell).min(content_width);
        let left = x + TABLE_CELL_PADDING;
        match alignment {
            TableAlignment::Center => left + content_width.saturating_sub(text_width) / 2,
            TableAlignment::Right => left + content_width.saturating_sub(text_width),
            TableAlignment::Left | TableAlignment::Unspecified => left,
        }
    }

    #[cfg(test)]
    pub(crate) fn cell_text_y(row_height: u32, line_count: usize) -> u32 {
        Self::cell_text_y_with_line_height(row_height, line_count, super::TABLE_LINE_HEIGHT)
    }

    pub(crate) fn cell_text_y_with_line_height(
        row_height: u32,
        line_count: usize,
        line_height: u32,
    ) -> u32 {
        let content_height = line_count.max(1) as u32 * line_height;
        row_height.saturating_sub(content_height) / 2
    }

    pub(crate) fn estimated_cell_text_width(cell: &str) -> u32 {
        cell.chars()
            .map(|character| {
                if character.is_ascii() {
                    ASCII_CELL_CHAR_WIDTH
                } else {
                    WIDE_CELL_CHAR_WIDTH
                }
            })
            .sum()
    }

    pub(super) fn cell_max_chars(width: u32) -> usize {
        (width.saturating_sub(TABLE_CELL_PADDING * 2) / WIDE_CELL_CHAR_WIDTH)
            .max(TABLE_MIN_CELL_CHARS as u32)
            .try_into()
            .unwrap_or(TABLE_MIN_CELL_CHARS)
    }

    pub(crate) fn row_fill(
        row_index: usize,
        palette: &crate::export_surface::SurfacePaintPalette,
    ) -> Option<image::Rgba<u8>> {
        if row_index == 0 {
            return Some(palette.table_header);
        }
        if row_index.is_multiple_of(2) {
            return Some(palette.table_even);
        }
        None
    }
}

pub(crate) struct SurfaceTableSpanLines;

impl SurfaceTableSpanLines {
    pub(super) fn wrap(spans: Vec<SurfaceTextSpan>, max_chars: usize) -> Vec<Vec<SurfaceTextSpan>> {
        let mut state = SurfaceTableSpanLineState::new(max_chars);
        for span in spans {
            state.push_span(&span);
        }
        state.finish()
    }
}

struct SurfaceTableSpanLineState {
    max_chars: usize,
    lines: Vec<Vec<SurfaceTextSpan>>,
    current_line: Vec<SurfaceTextSpan>,
    current_chars: usize,
}

impl SurfaceTableSpanLineState {
    fn new(max_chars: usize) -> Self {
        Self {
            max_chars: max_chars.max(1),
            lines: Vec::new(),
            current_line: Vec::new(),
            current_chars: 0,
        }
    }

    fn push_span(&mut self, span: &SurfaceTextSpan) {
        let mut text = String::new();
        for character in span.text.chars() {
            if self.current_chars == self.max_chars {
                self.push_segment(span, &mut text);
                self.start_new_line();
            }
            text.push(character);
            self.current_chars += 1;
        }
        self.push_segment(span, &mut text);
    }

    fn push_segment(&mut self, span: &SurfaceTextSpan, text: &mut String) {
        if text.is_empty() {
            return;
        }
        let mut segment = span.clone();
        segment.text = std::mem::take(text);
        self.current_line.push(segment);
    }

    fn start_new_line(&mut self) {
        if self.current_line.is_empty() {
            return;
        }
        self.lines.push(std::mem::take(&mut self.current_line));
        self.current_chars = 0;
    }

    fn finish(mut self) -> Vec<Vec<SurfaceTextSpan>> {
        self.start_new_line();
        if self.lines.is_empty() {
            return vec![vec![SurfaceTextSpan::plain(String::new())]];
        }
        self.lines
    }
}

pub(super) fn scale_u32(value: u32, scale: f32) -> u32 {
    if !scale.is_finite() || scale <= 0.0 {
        return value;
    }
    ((value as f32) * scale).round().max(1.0) as u32
}
