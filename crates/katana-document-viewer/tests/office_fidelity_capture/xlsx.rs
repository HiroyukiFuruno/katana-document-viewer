use super::*;

fn grid_cell(
    surface: &katana_document_viewer::DocumentSurfaceFrame,
    cell: &katana_document_viewer::DocumentGridCell,
) -> Value {
    let borders = surface.grid_cell_borders(cell.coordinate);
    json!({
        "row": cell.coordinate.row, "column": cell.coordinate.column, "text": &cell.text,
        "bounds": {"x": cell.bounds.x, "y": cell.bounds.y, "width": cell.bounds.width, "height": cell.bounds.height},
        "row_span": cell.row_span, "column_span": cell.column_span,
        "font": {"family": &cell.appearance.font_family, "size_px": cell.appearance.font_size_px, "text_color": &cell.appearance.text_color, "fill_color": &cell.appearance.fill_color, "bold": cell.appearance.bold, "italic": cell.appearance.italic, "underline": cell.appearance.underline, "strike": cell.appearance.strike, "horizontal_alignment": format!("{:?}", cell.appearance.horizontal_alignment), "vertical_alignment": format!("{:?}", cell.appearance.vertical_alignment), "wrap_text": cell.appearance.wrap_text},
        "borders": {"left": border_side(borders.and_then(|value| value.left.as_ref())), "right": border_side(borders.and_then(|value| value.right.as_ref())), "top": border_side(borders.and_then(|value| value.top.as_ref())), "bottom": border_side(borders.and_then(|value| value.bottom.as_ref()))},
    })
}

fn border_side(side: Option<&katana_document_viewer::DocumentGridBorderSide>) -> Value {
    match side {
        Some(side) => json!({"style": &side.style, "color": &side.color}),
        None => Value::Null,
    }
}

pub(super) fn capture_xlsx() -> TestResult<Value> {
    let mut session = DocumentSession::open(
        office_source("representative.xlsx", OfficeDocumentFormat::Xlsx)?,
        config(DocumentViewport::new(10_000, 10_000)),
    )?;
    let mut frame = session.frame()?;
    let sheet_count = frame.surface.item_labels().len();
    if sheet_count == 0 {
        return Err("XLSX session returned no sheet labels".into());
    }
    let mut sheets = Vec::with_capacity(sheet_count);
    for sheet_index in 0..sheet_count {
        if sheet_index > 0 {
            let _ = session.apply(DocumentSessionCommand::Viewer(DocumentViewerCommand::Next))?;
            frame = session.frame()?;
        }
        if frame.state.active_index != sheet_index {
            return Err(format!(
                "XLSX navigation did not reach sheet {sheet_index}: {}",
                frame.state.active_index
            )
            .into());
        }
        let grid = frame
            .surface
            .grid()
            .ok_or("XLSX frame did not expose a grid surface")?;
        let cells = grid
            .cells
            .iter()
            .map(|cell| grid_cell(&frame.surface, cell))
            .collect::<Vec<_>>();
        let merged_cell_count = grid
            .cells
            .iter()
            .filter(|cell| cell.row_span > 1 || cell.column_span > 1)
            .count();
        sheets.push(json!({"index": sheet_index, "label": frame.surface.item_labels()[sheet_index], "row_count": grid.row_count, "column_count": grid.column_count, "total_width": grid.total_width, "total_height": grid.total_height, "viewport": {"width": grid.viewport.width, "height": grid.viewport.height}, "merged_cell_count": merged_cell_count, "cells": cells}));
    }
    session.close();
    Ok(json!({"sheet_count": sheet_count, "sheets": sheets}))
}
