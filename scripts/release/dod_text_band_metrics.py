"""Title and body text-band acceptance metrics."""
from __future__ import annotations

import pathlib
import subprocess

try:
    from scripts.release.dod_config_geometry_a import *
    from scripts.release.dod_geometry_bands import *
except ModuleNotFoundError:
    from dod_config_geometry_a import *
    from dod_geometry_bands import *

def acceptance_artifact_title_body_text_errors(magick: str) -> list[str]:
    observed_by_path: dict[pathlib.Path, list[CropBand]] = {}
    for path, *_ in REQUIRED_ACCEPTANCE_TITLE_BODY_TEXT_BANDS:
        if path not in observed_by_path:
            observed_by_path[path] = acceptance_artifact_text_bands(magick, path)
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
        _min_height,
        _max_height,
        _min_area,
        _max_area,
    ) in REQUIRED_ACCEPTANCE_TITLE_BODY_TEXT_BANDS:
        label = f"{path.relative_to(ROOT)}:{name}"
        band = first_band_starting_in_y_range(
            observed_by_path.get(path, []), min_y, max_y
        )
        if band is not None:
            observed[label] = (
                band.min_x,
                band.max_x,
                band.min_y,
                band.max_y,
                band.area,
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
        ) in REQUIRED_ACCEPTANCE_TITLE_BODY_TEXT_BANDS
    }
    return acceptance_artifact_title_body_text_errors_from_values(
        observed, thresholds
    )


def acceptance_artifact_text_bands(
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
            "-colorspace",
            "Gray",
            "-threshold",
            "35%",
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
    return merge_connected_component_bands(
        connected_component_bands_from_text(result.stdout)
    )


def acceptance_artifact_title_body_text_errors_from_values(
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
                "acceptance artifact title/body crop missing expected text band: "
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
                "acceptance artifact title/body crop has wrong title/body text x position: "
                f"{label} x={observed_min_x}, expected {min_x}..{max_x}."
            )
        if observed_min_y < min_y or observed_min_y > max_y:
            errors.append(
                "acceptance artifact title/body crop has wrong title/body text y position: "
                f"{label} y={observed_min_y}, expected {min_y}..{max_y}."
            )
        if width < min_width or width > max_width:
            errors.append(
                "acceptance artifact title/body crop has wrong title/body text width: "
                f"{label} width={width}, expected {min_width}..{max_width}."
            )
        if height < min_height or height > max_height:
            errors.append(
                "acceptance artifact title/body crop has wrong title/body text height: "
                f"{label} height={height}, expected {min_height}..{max_height}."
            )
        if area < min_area or area > max_area:
            errors.append(
                "acceptance artifact title/body crop has wrong title/body text area: "
                f"{label} area={area}, expected {min_area}..{max_area}."
            )
    return errors
