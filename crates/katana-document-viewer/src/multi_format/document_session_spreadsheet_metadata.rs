use super::{SpreadsheetFrameMetadata, SpreadsheetViewerSession};

pub(super) fn frame_metadata(
    engine: &SpreadsheetViewerSession,
    sheet_index: usize,
) -> SpreadsheetFrameMetadata {
    let sheet = &engine.artifact().sheets[sheet_index];
    let auto_filter = engine.auto_filter(sheet_index);
    let visible_row_count = sheet
        .row_tracks
        .iter()
        .enumerate()
        .filter(|(row, track)| {
            !track.hidden
                && auto_filter
                    .is_none_or(|filter| filter.filtered_out_rows.binary_search(row).is_err())
        })
        .count();
    SpreadsheetFrameMetadata {
        sheet_index: sheet.index,
        visible_row_count,
        auto_filter: auto_filter.cloned(),
    }
}
