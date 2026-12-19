"""Table grid detection and geometry metrics."""
from __future__ import annotations

import pathlib
import subprocess

try:
    from scripts.release.dod_config_core import ROOT
    from scripts.release.dod_config_geometry_b import *
    from scripts.release.dod_geometry_bands import *
except ModuleNotFoundError:
    from dod_config_core import ROOT
    from dod_config_geometry_b import *
    from dod_geometry_bands import *

def acceptance_artifact_table_grid_errors(magick: str) -> list[str]:
    observed_by_path: dict[pathlib.Path, list[CropBand]] = {}
    for path, *_ in REQUIRED_ACCEPTANCE_TABLE_GRID_COMPONENTS:
        if path not in observed_by_path:
            observed_by_path[path] = acceptance_artifact_table_grid_components(magick, path)
    observed: dict[str, tuple[int, int, int, int, int]] = {}
    for (
        path,
        name,
        _min_x,
        _max_x,
        min_y,
        max_y,
        _min_width,
        _max_width,
        min_height,
        max_height,
        _min_area,
        _max_area,
    ) in REQUIRED_ACCEPTANCE_TABLE_GRID_COMPONENTS:
        label = f"{path.relative_to(ROOT)}:{name}"
        component = locate_table_grid_component(
            observed_by_path[path], min_y, max_y, min_height, max_height
        )
        if component is not None:
            observed[label] = (
                component.min_x,
                component.max_x,
                component.min_y,
                component.max_y,
                component.area,
            )
    thresholds = {
        f"{path.relative_to(ROOT)}:{name}": (
            min_x,
            max_x,
            min_y,
            max_y,
            min_width,
            max_width,
            min_height,
            max_height,
            min_area,
            max_area,
        )
        for (
            path,
            name,
            min_x,
            max_x,
            min_y,
            max_y,
            min_width,
            max_width,
            min_height,
            max_height,
            min_area,
            max_area,
        ) in REQUIRED_ACCEPTANCE_TABLE_GRID_COMPONENTS
    }
    return acceptance_artifact_table_grid_errors_from_values(observed, thresholds)


def acceptance_artifact_table_grid_components(
    magick: str, path: pathlib.Path
) -> list[CropBand]:
    if not path.is_file() or path.stat().st_size == 0:
        return []
    result = subprocess.run(
        [
            magick,
            str(path),
            "-alpha",
            "off",
            "-fx",
            "((r>0.22)&&(r<0.25)&&(abs(r-g)<0.002)&&(abs(g-b)<0.002))?1:0",
            "-define",
            "connected-components:verbose=true",
            "-connected-components",
            "8",
            "null:",
        ],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        check=False,
    )
    if result.returncode != 0:
        return []
    return [
        band
        for band in connected_component_bands_from_text(result.stdout)
        if band.max_x - band.min_x + 1 >= 700
    ]


def locate_table_grid_component(
    components: list[CropBand], min_y: int, max_y: int, min_height: int, max_height: int
) -> CropBand | None:
    candidates = [
        component
        for component in components
        if component.min_y >= min_y and component.min_y <= max_y
    ]
    if candidates:
        return max(candidates, key=lambda component: component.area)
    # 走査帯から外れていても、高さが一意に対応する表は実測の y で不合格にする。
    matches = [
        component for component in components
        if min_height <= component.max_y - component.min_y + 1 <= max_height
    ]
    return matches[0] if len(matches) == 1 else None


def acceptance_artifact_table_grid_errors_from_values(
    observed: dict[str, tuple[int, int, int, int, int]],
    thresholds: dict[str, tuple[int, int, int, int, int, int, int, int, int, int]],
) -> list[str]:
    errors: list[str] = []
    for label, (
        min_x,
        max_x,
        min_y,
        max_y,
        min_width,
        max_width,
        min_height,
        max_height,
        min_area,
        max_area,
    ) in thresholds.items():
        if label not in observed:
            errors.append(
                "acceptance artifact table-section crop missing expected table grid: "
                f"{label}."
            )
            continue
        observed_min_x, observed_max_x, observed_min_y, observed_max_y, area = (
            observed[label]
        )
        width = observed_max_x - observed_min_x + 1
        height = observed_max_y - observed_min_y + 1
        if observed_min_x < min_x or observed_min_x > max_x:
            errors.append(
                "acceptance artifact table-section crop has wrong table grid x position: "
                f"{label} x={observed_min_x}, expected {min_x}..{max_x}."
            )
        if observed_min_y < min_y or observed_min_y > max_y:
            errors.append(
                "acceptance artifact table-section crop has wrong table grid y position: "
                f"{label} y={observed_min_y}, expected {min_y}..{max_y}."
            )
        if width < min_width or width > max_width:
            errors.append(
                "acceptance artifact table-section crop has wrong table grid width: "
                f"{label} width={width}, expected {min_width}..{max_width}."
            )
        if height < min_height or height > max_height:
            errors.append(
                "acceptance artifact table-section crop has wrong table grid height: "
                f"{label} height={height}, expected {min_height}..{max_height}."
            )
        if area < min_area or area > max_area:
            errors.append(
                "acceptance artifact table-section crop has wrong table grid area: "
                f"{label} area={area}, expected {min_area}..{max_area}."
            )
    return errors
