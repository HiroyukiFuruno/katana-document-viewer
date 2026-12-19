"""Hover highlight difference geometry metrics."""
from __future__ import annotations

import pathlib
import subprocess

try:
    from scripts.release.dod_config_core import ROOT
    from scripts.release.dod_config_geometry_a import *
    from scripts.release.dod_geometry_bands import *
except ModuleNotFoundError:
    from dod_config_core import ROOT
    from dod_config_geometry_a import *
    from dod_geometry_bands import *

def acceptance_artifact_hover_highlight_errors(magick: str) -> list[str]:
    observed = {
        f"{before.relative_to(ROOT)} -> {after.relative_to(ROOT)}": (
            acceptance_artifact_hover_highlight_values(magick, before, after)
        )
        for before, after, *_ in REQUIRED_ACCEPTANCE_HOVER_HIGHLIGHT_BANDS
        if before.is_file()
        and before.stat().st_size > 0
        and after.is_file()
        and after.stat().st_size > 0
    }
    thresholds = {
        f"{before.relative_to(ROOT)} -> {after.relative_to(ROOT)}": (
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
            before,
            after,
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
        ) in REQUIRED_ACCEPTANCE_HOVER_HIGHLIGHT_BANDS
    }
    return acceptance_artifact_hover_highlight_errors_from_values(
        observed, thresholds
    )


def acceptance_artifact_hover_highlight_values(
    magick: str, before: pathlib.Path, after: pathlib.Path
) -> tuple[int, int, int, int, int]:
    result = subprocess.run(
        [
            magick,
            str(after),
            str(before),
            "-alpha",
            "off",
            "-compose",
            "difference",
            "-composite",
            "-fx",
            "((r+g+b) > 0.03) ? 1 : 0",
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
    highlight = max(bands, key=lambda band: band.area, default=None)
    if highlight is None:
        return (0, 0, 0, 0, 0)
    return (
        highlight.min_x,
        highlight.max_x,
        highlight.min_y,
        highlight.max_y,
        highlight.area,
    )


def acceptance_artifact_hover_highlight_errors_from_values(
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
            continue
        observed_min_x, observed_max_x, observed_min_y, observed_max_y, area = (
            observed[label]
        )
        width = observed_max_x - observed_min_x + 1
        height = observed_max_y - observed_min_y + 1
        if observed_min_x < min_x or observed_max_x > max_x:
            errors.append(
                "acceptance artifact hover highlight has wrong hover highlight x position: "
                f"{label} x={observed_min_x}..{observed_max_x}, "
                f"expected inside {min_x}..{max_x}."
            )
        if observed_min_y < min_y or observed_max_y > max_y:
            errors.append(
                "acceptance artifact hover highlight has wrong hover highlight y position: "
                f"{label} y={observed_min_y}..{observed_max_y}, "
                f"expected inside {min_y}..{max_y}."
            )
        if width < min_width or width > max_width:
            errors.append(
                "acceptance artifact hover highlight has wrong hover highlight width: "
                f"{label} width={width}, expected {min_width}..{max_width}."
            )
        if height < min_height or height > max_height:
            errors.append(
                "acceptance artifact hover highlight has wrong hover highlight height: "
                f"{label} height={height}, expected {min_height}..{max_height}."
            )
        if area < min_area or area > max_area:
            errors.append(
                "acceptance artifact hover highlight has wrong hover highlight area: "
                f"{label} area={area}, expected {min_area}..{max_area}."
            )
    return errors
