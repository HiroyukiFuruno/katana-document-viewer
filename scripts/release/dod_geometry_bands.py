"""Pure connected-component and underline geometry helpers."""
from __future__ import annotations

import re

class CropBand:
    def __init__(
        self, min_x: int, max_x: int, min_y: int, max_y: int, area: int
    ) -> None:
        self.min_x = min_x
        self.max_x = max_x
        self.min_y = min_y
        self.max_y = max_y
        self.area = area


def connected_component_bands_from_text(text: str) -> list[CropBand]:
    bands: list[CropBand] = []
    pattern = re.compile(
        r"^\s*\d+:\s+(?P<w>\d+)x(?P<h>\d+)\+(?P<x>\d+)\+(?P<y>\d+)"
        r"\s+[^ ]+\s+(?P<area>\d+)\s+(?:gray\(255\)|srgb\(255,255,255\))"
    )
    for line in text.splitlines():
        match = pattern.match(line)
        if not match:
            continue
        width = int(match.group("w"))
        height = int(match.group("h"))
        x = int(match.group("x"))
        y = int(match.group("y"))
        area = int(match.group("area"))
        if area < 5 or width == 0 or height == 0:
            continue
        bands.append(CropBand(x, x + width - 1, y, y + height - 1, area))
    return bands


def merge_connected_component_bands(components: list[CropBand]) -> list[CropBand]:
    merged: list[CropBand] = []
    for component in sorted(components, key=lambda band: (band.min_y, band.min_x)):
        if not merged or component.min_y > merged[-1].max_y + 5:
            merged.append(
                CropBand(
                    component.min_x,
                    component.max_x,
                    component.min_y,
                    component.max_y,
                    component.area,
                )
            )
            continue
        current = merged[-1]
        current.min_x = min(current.min_x, component.min_x)
        current.max_x = max(current.max_x, component.max_x)
        current.min_y = min(current.min_y, component.min_y)
        current.max_y = max(current.max_y, component.max_y)
        current.area += component.area
    return [
        band
        for band in merged
        if band.area >= 100 and band.max_x - band.min_x >= 20
    ]


def first_band_in_y_range(
    bands: list[CropBand], min_y: int, max_y: int
) -> CropBand | None:
    for band in bands:
        if band.min_y >= min_y and band.max_y <= max_y:
            return band
    return None


def first_band_starting_in_y_range(
    bands: list[CropBand], min_y: int, max_y: int
) -> CropBand | None:
    for band in bands:
        if band.min_y >= min_y and band.min_y <= max_y:
            return band
    return None


def bands_in_y_range(
    bands: list[CropBand], min_y: int, max_y: int
) -> list[CropBand]:
    return [
        band
        for band in bands
        if band.min_y >= min_y and band.max_y <= max_y
    ]


def link_band_from_mask(
    width: int,
    height: int,
    mask: bytes,
    expected_x: tuple[int, int] | None = None,
) -> CropBand | None:
    pixels = {index for index, value in enumerate(mask) if value >= 128}
    components: list[CropBand] = []
    while pixels:
        seed = pixels.pop()
        stack = [seed]
        points = [seed]
        while stack:
            current = stack.pop()
            x, y = current % width, current // width
            for nx in range(max(0, x - 1), min(width, x + 2)):
                for ny in range(max(0, y - 1), min(height, y + 2)):
                    neighbor = ny * width + nx
                    if neighbor in pixels:
                        pixels.remove(neighbor)
                        stack.append(neighbor)
                        points.append(neighbor)
        xs = [point % width for point in points]
        ys = [point // width for point in points]
        components.append(CropBand(min(xs), max(xs), min(ys), max(ys), len(points)))
    runs = [
        (run.start(), run.end() - 1, y)
        for y in range(height)
        for run in re.finditer(rb"\xff{10,}", mask[y * width : (y + 1) * width])
    ]
    candidates = []
    for min_x, max_x, y in runs:
        overlapping = [
            band
            for band in components
            if band.max_x >= min_x
            and band.min_x <= max_x
            and band.min_y <= y
            and band.max_y >= y - 24
        ]
        # 下線だけの複数行を文字と誤認しないよう、直上に文字の部分的な着色を要求する。
        if not any(
            0 < mask[row * width + min_x : row * width + max_x + 1].count(255) < max_x - min_x + 1
            for row in range(max(0, y - 24), y)
        ):
            continue
        in_expected_x = expected_x is not None and max_x >= expected_x[0] and min_x <= expected_x[1]
        candidates.append((in_expected_x, max_x - min_x + 1, min_x, max_x, overlapping))
    if not candidates:
        return None
    _, _, _, _, selected = max(candidates, key=lambda item: (item[0], item[1]))
    return CropBand(
        min(band.min_x for band in selected),
        max(band.max_x for band in selected),
        min(band.min_y for band in selected),
        max(band.max_y for band in selected),
        sum(band.area for band in selected),
    )
