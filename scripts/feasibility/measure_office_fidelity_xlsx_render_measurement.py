from __future__ import annotations
from typing import Any
from measure_office_fidelity_xml_geometry import normalize_color
from measure_office_fidelity_xlsx_source_analysis import source_font_difference, normalized_track_delta, candidate_tracks, candidate_cells, candidate_merges, border_metadata_difference


def xlsx_sheet_measure(source: dict[str, Any], candidate: dict[str, Any] | None) -> dict[str, Any]:
    source_cells = source["cells"]
    source_text_cells = [cell for cell in source_cells if cell["text"]]
    source_font_cells = [cell for cell in source_cells if cell["font_required"]]
    source_fill_cells = [cell for cell in source_cells if cell["fill_required"]]
    source_border_cells = [cell for cell in source_cells if cell["borders"]]
    if candidate is None:
        return {
            "index": source["index"],
            "source_name": source["name"],
            "candidate_name": None,
            "row_count_delta": -source["row_count"],
            "column_count_delta": -source["column_count"],
            "text_missing_count": len(source_text_cells),
            "text_mismatch_count": 0,
            "font_missing_count": len(source_font_cells),
            "font_difference_count": 0,
            "fill_missing_count": len(source_fill_cells),
            "fill_difference_count": 0,
            "border_metadata_missing_count": len(source_border_cells),
            "border_difference_count": 0,
            "merged_cell_missing_count": len(source["merges"]),
            "row_track_mean_absolute_delta": None,
            "column_track_mean_absolute_delta": None,
        }

    cells = candidate_cells(candidate)
    text_missing = 0
    text_mismatch = 0
    for source_cell in source_text_cells:
        candidate_cell = cells.get((source_cell["row"], source_cell["column"]))
        candidate_text = candidate_cell.get("text") if candidate_cell is not None else None
        if not isinstance(candidate_text, str) or not candidate_text:
            text_missing += 1
        elif candidate_text != source_cell["text"]:
            text_mismatch += 1

    font_missing = 0
    font_difference = 0
    for source_cell in source_font_cells:
        candidate_cell = cells.get((source_cell["row"], source_cell["column"]))
        font = candidate_cell.get("font") if candidate_cell is not None else None
        if not isinstance(font, dict):
            font_missing += 1
        elif source_font_difference(source_cell["font"], font):
            font_difference += 1

    fill_missing = 0
    fill_difference = 0
    for source_cell in source_fill_cells:
        candidate_cell = cells.get((source_cell["row"], source_cell["column"]))
        font = candidate_cell.get("font") if candidate_cell is not None else None
        color = normalize_color(font.get("fill_color")) if isinstance(font, dict) else None
        if color is None:
            fill_missing += 1
        elif color != source_cell["fill_color"]:
            fill_difference += 1

    border_metadata_missing = 0
    border_difference = 0
    for source_cell in source_border_cells:
        candidate_cell = cells.get((source_cell["row"], source_cell["column"]))
        candidate_borders = candidate_cell.get("borders") if candidate_cell is not None else None
        missing, different = border_metadata_difference(source_cell["borders"], candidate_borders)
        border_metadata_missing += int(missing)
        border_difference += int(different)

    source_merges = set(tuple(value) for value in source["merges"])
    merged_missing = len(source_merges - candidate_merges(candidate))
    return {
        "index": source["index"],
        "source_name": source["name"],
        "candidate_name": candidate.get("label"),
        "row_count_delta": int(candidate["row_count"]) - source["row_count"],
        "column_count_delta": int(candidate["column_count"]) - source["column_count"],
        "text_missing_count": text_missing,
        "text_mismatch_count": text_mismatch,
        "font_missing_count": font_missing,
        "font_difference_count": font_difference,
        "fill_missing_count": fill_missing,
        "fill_difference_count": fill_difference,
        "border_metadata_missing_count": border_metadata_missing,
        "border_difference_count": border_difference,
        "merged_cell_missing_count": merged_missing,
        "row_track_mean_absolute_delta": normalized_track_delta(
            source["row_heights"], candidate_tracks(candidate, "row")
        ),
        "column_track_mean_absolute_delta": normalized_track_delta(
            source["column_widths"], candidate_tracks(candidate, "column")
        ),
    }


def xlsx_measure(
    source: dict[str, Any],
    candidate: dict[str, Any],
    reference_page_count: int,
    candidate_renders_borders: bool,
) -> dict[str, Any]:
    candidate_sheets = {int(sheet["index"]): sheet for sheet in candidate.get("sheets", [])}
    sheets = [
        xlsx_sheet_measure(source_sheet, candidate_sheets.get(source_sheet["index"]))
        for source_sheet in source["sheets"]
    ]
    aggregate_keys = (
        "text_missing_count",
        "text_mismatch_count",
        "font_missing_count",
        "font_difference_count",
        "fill_missing_count",
        "fill_difference_count",
        "border_metadata_missing_count",
        "border_difference_count",
        "merged_cell_missing_count",
    )
    missing_element_count = sum(
        sum(
            int(sheet[key])
            for key in (
                "text_missing_count",
                "font_missing_count",
                "fill_missing_count",
                "border_metadata_missing_count",
                "merged_cell_missing_count",
            )
        )
        for sheet in sheets
    )
    source_border_cell_count = sum(
        sum(bool(cell["borders"]) for cell in source_sheet["cells"])
        for source_sheet in source["sheets"]
    )
    candidate_api_exposes_borders = all(
        int(sheet["border_metadata_missing_count"]) == 0 for sheet in sheets
    )
    return {
        "source_sheet_count": source["sheet_count"],
        "candidate_sheet_count": int(candidate.get("sheet_count", 0)),
        "worksheet_count_delta": int(candidate.get("sheet_count", 0)) - source["sheet_count"],
        "source_reference_pdf_page_count": reference_page_count,
        "candidate_pagination_representation": "continuous_grid",
        "candidate_page_count": None,
        "pagination_missing_page_surface_count": reference_page_count,
        "candidate_api_exposes_borders": candidate_api_exposes_borders,
        "candidate_ui_renders_custom_cell_borders": candidate_renders_borders,
        "border_visual_missing_count": 0 if candidate_renders_borders else source_border_cell_count,
        "missing_element_count": missing_element_count,
        "sheets": sheets,
        "totals": {key: sum(int(sheet[key]) for sheet in sheets) for key in aggregate_keys},
    }
