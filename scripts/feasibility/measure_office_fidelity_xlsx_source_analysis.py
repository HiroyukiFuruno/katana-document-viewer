from __future__ import annotations
import math
import zipfile
from pathlib import Path
from typing import Any
from xml.etree import ElementTree
from measure_office_fidelity_common import NS
from measure_office_fidelity_runtime import FidelityError
from measure_office_fidelity_xml_geometry import (
    cell_coordinate,
    cell_range,
    float_attribute,
    font_descriptor,
    integer_attribute,
    normalize_color,
    qname,
    shared_strings,
    source_cell_text,
    style_descriptors,
    worksheet_paths,
)


def source_xlsx(path: Path) -> dict[str, Any]:
    with zipfile.ZipFile(path) as archive:
        workbook = ElementTree.fromstring(archive.read("xl/workbook.xml"))
        sheet_names = [sheet.attrib.get("name", "") for sheet in workbook.findall("main:sheets/main:sheet", NS)]
        styles = ElementTree.fromstring(archive.read("xl/styles.xml"))
        fonts, fills, borders, cell_xfs = style_descriptors(styles)
        strings = shared_strings(archive)
        paths = worksheet_paths(archive)
        if len(paths) != len(sheet_names):
            raise FidelityError(
                f"workbook sheet mapping is ambiguous: names={len(sheet_names)}, xml={len(paths)}"
            )
        sheets = []
        for index, sheet_path in enumerate(paths):
            root = ElementTree.fromstring(archive.read(sheet_path))
            dimension = root.find(qname("dimension"))
            dimension_ref = dimension.attrib.get("ref", "A1") if dimension is not None else "A1"
            _, _, max_row, max_column = cell_range(dimension_ref)
            format_properties = root.find(qname("sheetFormatPr"))
            default_row_height = float_attribute(format_properties, "defaultRowHeight", 15.0)
            default_column_width = float_attribute(format_properties, "defaultColWidth", 8.0)
            if default_column_width == 8.0 and format_properties is not None:
                default_column_width = float_attribute(format_properties, "baseColWidth", 8.0)
            row_heights = [default_row_height] * (max_row + 1)
            column_widths = [default_column_width] * (max_column + 1)
            for column in root.findall(f"{qname('cols')}/{qname('col')}"):
                start = integer_attribute(column, "min", 1) - 1
                end = integer_attribute(column, "max", start + 1) - 1
                width = float_attribute(column, "width", default_column_width)
                for column_index in range(max(0, start), min(max_column, end) + 1):
                    column_widths[column_index] = width
            cells = []
            for row in root.findall(f"{qname('sheetData')}/{qname('row')}"):
                row_index = integer_attribute(row, "r", 1) - 1
                if 0 <= row_index <= max_row:
                    row_heights[row_index] = float_attribute(row, "ht", default_row_height)
                for cell in row.findall(qname("c")):
                    reference = cell.attrib.get("r")
                    if reference is None:
                        raise FidelityError("XLSX cell has no coordinate")
                    cell_row, cell_column = cell_coordinate(reference)
                    style_index = integer_attribute(cell, "s")
                    if style_index >= len(cell_xfs):
                        raise FidelityError(f"XLSX style index is out of range: {style_index}")
                    style = cell_xfs[style_index]
                    font_id = style["font_id"]
                    fill_id = style["fill_id"]
                    cells.append(
                        {
                            "row": cell_row,
                            "column": cell_column,
                            "text": source_cell_text(cell, strings),
                            "font_required": font_id != 0,
                            "fill_required": fill_id != 0,
                            "borders": borders[style["border_id"]]
                            if style["border_id"] < len(borders)
                            else {},
                            "font": fonts[font_id] if font_id < len(fonts) else font_descriptor(None),
                            "fill_color": fills[fill_id] if fill_id < len(fills) else None,
                        }
                    )
            merges = [
                cell_range(merge.attrib["ref"])
                for merge in root.findall(f"{qname('mergeCells')}/{qname('mergeCell')}")
            ]
            sheets.append(
                {
                    "index": index,
                    "name": sheet_names[index],
                    "row_count": max_row + 1,
                    "column_count": max_column + 1,
                    "row_heights": row_heights,
                    "column_widths": column_widths,
                    "cells": cells,
                    "merges": merges,
                }
            )
    return {"sheet_count": len(sheets), "sheets": sheets}


def source_font_difference(expected: dict[str, Any], candidate: dict[str, Any]) -> bool:
    family = expected.get("name")
    if isinstance(family, str) and family and candidate.get("family") != family:
        return True
    expected_size = expected.get("size_px")
    candidate_size = candidate.get("size_px")
    if isinstance(expected_size, float) and not math.isnan(expected_size):
        if not isinstance(candidate_size, (int, float)) or abs(float(candidate_size) - expected_size) > 0.01:
            return True
    for attribute in ("bold", "italic"):
        if bool(expected.get(attribute)) != bool(candidate.get(attribute)):
            return True
    expected_color = normalize_color(expected.get("color"))
    if expected_color is not None and normalize_color(candidate.get("text_color")) != expected_color:
        return True
    return False


def normalized_track_delta(source: list[float], candidate: list[float | int | None]) -> float | None:
    if len(source) != len(candidate) or not source or any(value is None for value in candidate):
        return None
    source_total = sum(source)
    candidate_total = sum(float(value) for value in candidate if value is not None)
    if source_total <= 0 or candidate_total <= 0:
        return None
    return sum(
        abs(source_value / source_total - float(candidate_value) / candidate_total)
        for source_value, candidate_value in zip(source, candidate)
    ) / len(source)


def candidate_tracks(sheet: dict[str, Any], axis: str) -> list[int | None]:
    count_key = "column_count" if axis == "column" else "row_count"
    span_key = "column_span" if axis == "column" else "row_span"
    size_key = "width" if axis == "column" else "height"
    values: list[int | None] = []
    for index in range(int(sheet[count_key])):
        candidates = [
            int(cell["bounds"][size_key])
            for cell in sheet["cells"]
            if int(cell[axis]) == index and int(cell[span_key]) == 1
        ]
        values.append(min(candidates) if candidates else None)
    return values


def candidate_cells(sheet: dict[str, Any]) -> dict[tuple[int, int], dict[str, Any]]:
    return {
        (int(cell["row"]), int(cell["column"])): cell
        for cell in sheet.get("cells", [])
    }


def candidate_merges(sheet: dict[str, Any]) -> set[tuple[int, int, int, int]]:
    merges = set()
    for cell in sheet.get("cells", []):
        row_span = int(cell["row_span"])
        column_span = int(cell["column_span"])
        if row_span > 1 or column_span > 1:
            row = int(cell["row"])
            column = int(cell["column"])
            merges.add((row, column, row + row_span - 1, column + column_span - 1))
    return merges


def border_metadata_difference(expected: dict[str, dict[str, str | None]], candidate: Any) -> tuple[bool, bool]:
    if not isinstance(candidate, dict):
        return True, False
    difference = False
    for side_name, expected_side in expected.items():
        candidate_side = candidate.get(side_name)
        if not isinstance(candidate_side, dict):
            return True, False
        if candidate_side.get("style") != expected_side["style"]:
            difference = True
        expected_color = normalize_color(expected_side.get("color"))
        if expected_color is not None and normalize_color(candidate_side.get("color")) != expected_color:
            difference = True
    return False, difference
