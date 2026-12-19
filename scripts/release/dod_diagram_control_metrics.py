"""Diagram control icon and strip metrics."""
from __future__ import annotations

import pathlib

try:
    from scripts.release.dod_config_core import ROOT
    from scripts.release.dod_config_geometry_a import *
    from scripts.release.dod_config_geometry_b import *
    from scripts.release.dod_image_metrics import *
except ModuleNotFoundError:
    from dod_config_core import ROOT
    from dod_config_geometry_a import *
    from dod_config_geometry_b import *
    from dod_image_metrics import *

def _path_label(path: pathlib.Path) -> str:
    try:
        return str(path.relative_to(ROOT))
    except ValueError:
        return str(path)

def acceptance_artifact_diagram_control_icon_grid_errors(
    magick: str, path: pathlib.Path
) -> list[str]:
    if not path.is_file() or path.stat().st_size == 0:
        return []
    observed: dict[str, float] = {}
    for command, x, y, width, height, _, _ in REQUIRED_ACCEPTANCE_DIAGRAM_CONTROL_ICON_CELLS:
        observed[command] = magick_float(
            magick,
            [
                str(path),
                "-crop",
                f"{width}x{height}+{x}+{y}",
                "+repage",
                "-alpha",
                "off",
                "-colorspace",
                "Gray",
                "-threshold",
                "35%",
                "-format",
                "%[fx:mean*w*h]",
                "info:",
            ],
        )
    thresholds = {
        command: (min_pixels, max_pixels)
        for command, _, _, _, _, min_pixels, max_pixels in (
            REQUIRED_ACCEPTANCE_DIAGRAM_CONTROL_ICON_CELLS
        )
    }
    return acceptance_artifact_diagram_control_icon_grid_errors_from_values(
        observed, thresholds, _path_label(path)
    )


def acceptance_artifact_diagram_control_icon_grid_errors_from_values(
    observed: dict[str, float],
    thresholds: dict[str, tuple[int, int]],
    label: str,
) -> list[str]:
    errors: list[str] = []
    for command, (min_pixels, max_pixels) in thresholds.items():
        if command not in observed:
            errors.append(
                "acceptance artifact diagram control icon crop missing expected cell: "
                f"{label} missing `{command}`."
            )
            continue
        bright_pixels = observed[command]
        if bright_pixels < min_pixels:
            errors.append(
                "acceptance artifact diagram control icon crop has too few bright glyph pixels: "
                f"{label} `{command}` has {bright_pixels:.0f}, expected at least "
                f"{min_pixels}."
            )
        if bright_pixels > max_pixels:
            errors.append(
                "acceptance artifact diagram control icon crop has too many bright glyph pixels: "
                f"{label} `{command}` has {bright_pixels:.0f}, expected at most "
                f"{max_pixels}."
            )
    return errors


def acceptance_artifact_diagram_control_strip_errors(magick: str) -> list[str]:
    observed: dict[str, dict[str, float]] = {}
    thresholds: dict[str, dict[str, tuple[int, int]]] = {}
    for path, name, crop_x, crop_y, _crop_width, _crop_height in (
        REQUIRED_ACCEPTANCE_DIAGRAM_CONTROL_STRIP_REGIONS
    ):
        label = f"{path.relative_to(ROOT)}:{name}"
        thresholds[label] = REQUIRED_ACCEPTANCE_DIAGRAM_CONTROL_STRIP_CELL_THRESHOLDS
        if path.is_file() and path.stat().st_size > 0:
            observed[label] = acceptance_artifact_diagram_control_strip_cell_values(
                magick, path, crop_x, crop_y
            )
    return acceptance_artifact_diagram_control_strip_errors_from_values(
        observed, thresholds
    )


def acceptance_artifact_diagram_control_strip_cell_values(
    magick: str,
    path: pathlib.Path,
    crop_x: int,
    crop_y: int,
) -> dict[str, float]:
    observed: dict[str, float] = {}
    for command, x, y, width, height, _, _ in (
        REQUIRED_ACCEPTANCE_DIAGRAM_CONTROL_ICON_CELLS
    ):
        observed[command] = magick_float(
            magick,
            [
                str(path),
                "-crop",
                f"{width}x{height}+{crop_x + x}+{crop_y + y}",
                "+repage",
                "-alpha",
                "off",
                "-colorspace",
                "Gray",
                "-threshold",
                "35%",
                "-format",
                "%[fx:mean*w*h]",
                "info:",
            ],
        )
    return observed


def acceptance_artifact_diagram_control_strip_errors_from_values(
    observed: dict[str, dict[str, float]],
    thresholds: dict[str, dict[str, tuple[int, int]]],
) -> list[str]:
    errors: list[str] = []
    for label, expected_cells in thresholds.items():
        if label not in observed:
            errors.append(
                "acceptance artifact diagram control strip missing expected right-edge cells: "
                f"{label}."
            )
            continue
        actual_cells = observed[label]
        for command, (min_pixels, max_pixels) in expected_cells.items():
            if command not in actual_cells:
                errors.append(
                    "acceptance artifact diagram control strip missing expected control cell: "
                    f"{label} `{command}`."
                )
                continue
            bright_pixels = actual_cells[command]
            if bright_pixels < min_pixels:
                errors.append(
                    "acceptance artifact diagram control strip has too few right-edge control pixels: "
                    f"{label} `{command}` has {bright_pixels:.0f}, expected at least "
                    f"{min_pixels}."
                )
            if bright_pixels > max_pixels:
                errors.append(
                    "acceptance artifact diagram control strip has too many right-edge control pixels: "
                    f"{label} `{command}` has {bright_pixels:.0f}, expected at most "
                    f"{max_pixels}."
                )
    return errors
