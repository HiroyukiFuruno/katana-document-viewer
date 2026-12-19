"""Blue link underline geometry metrics."""
from __future__ import annotations

import pathlib
import subprocess

try:
    from scripts.release.dod_config_geometry_b import REQUIRED_ACCEPTANCE_LINK_UNDERLINE_BANDS
    from scripts.release.dod_config_core import ROOT
    from scripts.release.dod_config_geometry_a import *
    from scripts.release.dod_geometry_bands import *
except ModuleNotFoundError:
    from dod_config_geometry_b import REQUIRED_ACCEPTANCE_LINK_UNDERLINE_BANDS
    from dod_config_core import ROOT
    from dod_config_geometry_a import *
    from dod_geometry_bands import *

def acceptance_artifact_link_underline_errors(magick: str) -> list[str]:
    observed = {}
    for path, min_x, max_x, *_ in REQUIRED_ACCEPTANCE_LINK_UNDERLINE_BANDS:
        if path.is_file() and path.stat().st_size > 0:
            observed[str(path.relative_to(ROOT))] = acceptance_artifact_link_underline_values(
                magick, path, (min_x, max_x)
            )
    thresholds = {
        str(path.relative_to(ROOT)): (
            min_x,
            max_x,
            min_y,
            max_y,
            min_width,
            max_width,
            min_area,
            max_area,
            min_bottom_pixels,
        )
        for (
            path,
            min_x,
            max_x,
            min_y,
            max_y,
            min_width,
            max_width,
            min_area,
            max_area,
            min_bottom_pixels,
        ) in REQUIRED_ACCEPTANCE_LINK_UNDERLINE_BANDS
    }
    return acceptance_artifact_link_underline_errors_from_values(observed, thresholds)


def acceptance_artifact_link_underline_values(
    magick: str, path: pathlib.Path, expected_x: tuple[int, int] | None = None
) -> tuple[int, int, int, int, int, float]:
    result = subprocess.run(
        [
            magick,
            str(path),
            "-alpha",
            "off",
            "-fx",
            "(b > r + 0.08 && b > g + 0.02 && b > 0.35) ? 1 : 0",
            "-depth",
            "8",
            "-define",
            "pgm:format=raw",
            "pgm:-",
        ],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        check=False,
    )
    if result.returncode != 0:
        return (0, 0, 0, 0, 0, 0.0)
    pgm = result.stdout
    if not pgm.startswith(b"P5"):
        return (0, 0, 0, 0, 0, 0.0)
    header_end = pgm.find(b"\n255\n", 2)
    if header_end < 0:
        return (0, 0, 0, 0, 0, 0.0)
    dimensions = pgm[2:header_end].split()
    if len(dimensions) != 2:
        return (0, 0, 0, 0, 0, 0.0)
    width, height = (int(value) for value in dimensions)
    mask = pgm[header_end + len(b"\n255\n") :]
    if len(mask) != width * height:
        return (0, 0, 0, 0, 0, 0.0)
    link_band = link_band_from_mask(width, height, mask, expected_x)
    if link_band is None:
        return (0, 0, 0, 0, 0, 0.0)
    bottom_pixels = float(
        sum(
            mask[link_band.max_y * width + x] >= 128
            for x in range(link_band.min_x, link_band.max_x + 1)
        )
    )
    return (
        link_band.min_x,
        link_band.max_x,
        link_band.min_y,
        link_band.max_y,
        link_band.area,
        bottom_pixels,
    )


def acceptance_artifact_link_underline_errors_from_values(
    observed: dict[str, tuple[int, int, int, int, int, float]],
    thresholds: dict[str, tuple[int, int, int, int, int, int, int, int, int]],
) -> list[str]:
    errors: list[str] = []
    for label, (
        min_x,
        max_x,
        min_y,
        max_y,
        min_width,
        max_width,
        min_area,
        max_area,
        min_bottom_pixels,
    ) in thresholds.items():
        if label not in observed:
            continue
        observed_min_x, observed_max_x, observed_min_y, observed_max_y, area, bottom_pixels = (
            observed[label]
        )
        width = observed_max_x - observed_min_x + 1
        if observed_min_x < min_x or observed_max_x > max_x:
            errors.append(
                "acceptance artifact link underline has wrong x position: "
                f"{label} x={observed_min_x}..{observed_max_x}, "
                f"expected inside {min_x}..{max_x}."
            )
        if observed_min_y < min_y or observed_max_y > max_y:
            errors.append(
                "acceptance artifact link underline has wrong y position: "
                f"{label} y={observed_min_y}..{observed_max_y}, "
                f"expected inside {min_y}..{max_y}."
            )
        if width < min_width or width > max_width:
            errors.append(
                "acceptance artifact link underline has wrong link underline width: "
                f"{label} width={width}, expected {min_width}..{max_width}."
            )
        if area < min_area or area > max_area:
            errors.append(
                "acceptance artifact link underline has wrong blue component area: "
                f"{label} area={area}, expected {min_area}..{max_area}."
            )
        if bottom_pixels < min_bottom_pixels:
            errors.append(
                "acceptance artifact link underline has too few underline pixels: "
                f"{label} bottom_pixels={bottom_pixels:.0f}, expected at least "
                f"{min_bottom_pixels}."
            )
    return errors
