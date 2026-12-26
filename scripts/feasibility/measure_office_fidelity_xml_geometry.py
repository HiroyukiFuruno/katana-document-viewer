from __future__ import annotations
import math
import re
import zipfile
from typing import Any
from xml.etree import ElementTree
from measure_office_fidelity_common import NS, SPREADSHEET_NS
from measure_office_fidelity_runtime import FidelityError


def qname(name: str) -> str:
    return f"{{{SPREADSHEET_NS}}}{name}"


def normalize_color(value: Any) -> str | None:
    if not isinstance(value, str):
        return None
    normalized = value.strip().lstrip("#").upper()
    if len(normalized) == 8:
        normalized = normalized[-6:]
    if len(normalized) != 6 or not re.fullmatch(r"[0-9A-F]{6}", normalized):
        return None
    return normalized


def cell_coordinate(reference: str) -> tuple[int, int]:
    match = re.fullmatch(r"([A-Za-z]+)([1-9][0-9]*)", reference)
    if match is None:
        raise FidelityError(f"unsupported XLSX cell reference: {reference!r}")
    letters, row_text = match.groups()
    column = 0
    for letter in letters.upper():
        column = column * 26 + ord(letter) - ord("A") + 1
    return int(row_text) - 1, column - 1


def cell_range(reference: str) -> tuple[int, int, int, int]:
    start, _, end = reference.partition(":")
    start_row, start_column = cell_coordinate(start)
    end_row, end_column = cell_coordinate(end or start)
    return start_row, start_column, end_row, end_column


def xml_text(element: ElementTree.Element | None) -> str:
    if element is None:
        return ""
    return "".join(part for part in element.itertext() if part)


def float_attribute(element: ElementTree.Element | None, attribute: str, default: float) -> float:
    if element is None:
        return default
    try:
        return float(element.attrib.get(attribute, default))
    except ValueError as error:
        raise FidelityError(f"invalid {attribute} in OOXML: {element.attrib.get(attribute)!r}") from error


def integer_attribute(element: ElementTree.Element, attribute: str, default: int = 0) -> int:
    try:
        return int(element.attrib.get(attribute, default))
    except ValueError as error:
        raise FidelityError(f"invalid {attribute} in OOXML: {element.attrib.get(attribute)!r}") from error


def shared_strings(archive: zipfile.ZipFile) -> list[str]:
    try:
        root = ElementTree.fromstring(archive.read("xl/sharedStrings.xml"))
    except KeyError:
        return []
    return [xml_text(item) for item in root.findall("main:si", NS)]


def font_descriptor(font: ElementTree.Element | None) -> dict[str, Any]:
    if font is None:
        return {"name": None, "size_px": None, "bold": False, "italic": False, "color": None}
    color = font.find(qname("color"))
    return {
        "name": font.find(qname("name")).attrib.get("val")
        if font.find(qname("name")) is not None
        else None,
        "size_px": float_attribute(font.find(qname("sz")), "val", math.nan),
        "bold": font.find(qname("b")) is not None,
        "italic": font.find(qname("i")) is not None,
        "color": normalize_color(color.attrib.get("rgb")) if color is not None else None,
    }


def fill_color(fill: ElementTree.Element | None) -> str | None:
    if fill is None:
        return None
    foreground = fill.find(f"{qname('patternFill')}/{qname('fgColor')}")
    return normalize_color(foreground.attrib.get("rgb")) if foreground is not None else None


def border_descriptor(border: ElementTree.Element | None) -> dict[str, dict[str, str | None]]:
    if border is None:
        return {}
    result = {}
    for name in ("left", "right", "top", "bottom"):
        side = border.find(qname(name))
        if side is None or not side.attrib.get("style"):
            continue
        color = side.find(qname("color"))
        result[name] = {
            "style": side.attrib["style"],
            "color": normalize_color(color.attrib.get("rgb")) if color is not None else None,
        }
    return result


def style_descriptors(
    root: ElementTree.Element,
) -> tuple[list[dict[str, Any]], list[str | None], list[dict[str, dict[str, str | None]]], list[dict[str, int]]]:
    fonts_root = root.find(qname("fonts"))
    fills_root = root.find(qname("fills"))
    borders_root = root.find(qname("borders"))
    cell_xfs_root = root.find(qname("cellXfs"))
    fonts = [font_descriptor(font) for font in (list(fonts_root) if fonts_root is not None else [])]
    fills = [fill_color(fill) for fill in (list(fills_root) if fills_root is not None else [])]
    borders = [
        border_descriptor(border) for border in (list(borders_root) if borders_root is not None else [])
    ]
    cell_xfs = []
    for xf in list(cell_xfs_root) if cell_xfs_root is not None else []:
        cell_xfs.append(
            {
                "font_id": integer_attribute(xf, "fontId"),
                "fill_id": integer_attribute(xf, "fillId"),
                "border_id": integer_attribute(xf, "borderId"),
            }
        )
    if not cell_xfs:
        cell_xfs.append({"font_id": 0, "fill_id": 0, "border_id": 0})
    return fonts, fills, borders, cell_xfs


def source_cell_text(cell: ElementTree.Element, strings: list[str]) -> str:
    cell_type = cell.attrib.get("t")
    if cell_type == "inlineStr":
        return xml_text(cell.find(qname("is")))
    value = cell.find(qname("v"))
    if value is None or value.text is None:
        return ""
    if cell_type == "s":
        index = int(value.text)
        try:
            return strings[index]
        except IndexError as error:
            raise FidelityError(f"shared string index is out of range: {index}") from error
    return value.text


def worksheet_paths(archive: zipfile.ZipFile) -> list[str]:
    paths = [
        name
        for name in archive.namelist()
        if re.fullmatch(r"xl/worksheets/sheet[0-9]+\.xml", name)
    ]
    return sorted(paths, key=lambda path: int(re.search(r"sheet([0-9]+)\.xml$", path).group(1)))
