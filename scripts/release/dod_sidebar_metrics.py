"""Sidebar selected-row geometry metrics."""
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

def acceptance_artifact_sidebar_selected_row_errors(magick: str) -> list[str]:
    observed = {
        str(path.relative_to(ROOT)): (
            acceptance_artifact_sidebar_selected_row_values(magick, path)
        )
        for path, *_ in REQUIRED_ACCEPTANCE_SIDEBAR_SELECTED_ROW_BANDS
        if path.is_file() and path.stat().st_size > 0
    }
    thresholds = {
        str(path.relative_to(ROOT)): (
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
        ) in REQUIRED_ACCEPTANCE_SIDEBAR_SELECTED_ROW_BANDS
    }
    return acceptance_artifact_sidebar_selected_row_errors_from_values(
        observed, thresholds
    )


def acceptance_artifact_sidebar_selected_row_values(
    magick: str, path: pathlib.Path
) -> tuple[int, int, int, int, int]:
    result = subprocess.run(
        [
            magick,
            str(path),
            "-alpha",
            "off",
            "-fx",
            "((b>0.35)&&(g>0.20)&&(r<0.25))?1:0",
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
        return (0, 0, 0, 0, 0)
    bands = connected_component_bands_from_text(result.stdout)
    selected_row = max(bands, key=lambda band: band.area, default=None)
    if selected_row is None:
        return (0, 0, 0, 0, 0)
    return (
        selected_row.min_x,
        selected_row.max_x,
        selected_row.min_y,
        selected_row.max_y,
        selected_row.area,
    )


def acceptance_artifact_sidebar_selected_row_errors_from_values(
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
                "acceptance artifact sidebar selected-row missing expected artifact: "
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
                "acceptance artifact sidebar selected-row has wrong sidebar selected-row x position: "
                f"{label} x={observed_min_x}, expected {min_x}..{max_x}."
            )
        if observed_min_y < min_y or observed_min_y > max_y:
            errors.append(
                "acceptance artifact sidebar selected-row has wrong sidebar selected-row y position: "
                f"{label} y={observed_min_y}, expected {min_y}..{max_y}."
            )
        if width < min_width or width > max_width:
            errors.append(
                "acceptance artifact sidebar selected-row has wrong sidebar selected-row width: "
                f"{label} width={width}, expected {min_width}..{max_width}."
            )
        if height < min_height or height > max_height:
            errors.append(
                "acceptance artifact sidebar selected-row has wrong sidebar selected-row height: "
                f"{label} height={height}, expected {min_height}..{max_height}."
            )
        if area < min_area or area > max_area:
            errors.append(
                "acceptance artifact sidebar selected-row has wrong sidebar selected-row area: "
                f"{label} area={area}, expected {min_area}..{max_area}."
            )
    return errors
