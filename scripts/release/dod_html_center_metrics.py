"""Centered HTML text-band metrics."""
from __future__ import annotations

import pathlib

try:
    from scripts.release.dod_config_geometry_b import REQUIRED_ACCEPTANCE_HTML_CENTER_TEXT_BANDS
    from scripts.release.dod_config_core import ROOT
    from scripts.release.dod_config_geometry_a import *
    from scripts.release.dod_geometry_bands import *
    from scripts.release.dod_text_band_metrics import acceptance_artifact_text_bands
except ModuleNotFoundError:
    from dod_config_geometry_b import REQUIRED_ACCEPTANCE_HTML_CENTER_TEXT_BANDS
    from dod_config_core import ROOT
    from dod_config_geometry_a import *
    from dod_geometry_bands import *
    from dod_text_band_metrics import acceptance_artifact_text_bands

def acceptance_artifact_html_center_text_errors(magick: str) -> list[str]:
    observed_by_path: dict[pathlib.Path, list[CropBand]] = {}
    for path, *_ in REQUIRED_ACCEPTANCE_HTML_CENTER_TEXT_BANDS:
        if path not in observed_by_path:
            observed_by_path[path] = acceptance_artifact_text_bands(magick, path)
    observed: dict[str, tuple[int, int, int, int, int]] = {}
    thresholds: dict[str, tuple[int, int, int, int, int, int]] = {}
    for (
        path,
        name,
        min_y,
        max_y,
        min_center_x,
        max_center_x,
        min_width,
        max_width,
        min_area,
        max_area,
    ) in REQUIRED_ACCEPTANCE_HTML_CENTER_TEXT_BANDS:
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
        thresholds[label] = (
            min_center_x,
            max_center_x,
            min_width,
            max_width,
            min_area,
            max_area,
        )
    return acceptance_artifact_html_center_text_errors_from_values(
        observed, thresholds
    )


def acceptance_artifact_html_center_text_errors_from_values(
    observed: dict[str, tuple[int, int, int, int, int]],
    thresholds: dict[str, tuple[int, int, int, int, int, int]],
) -> list[str]:
    errors: list[str] = []
    for label, (
        min_center_x,
        max_center_x,
        min_width,
        max_width,
        min_area,
        max_area,
    ) in thresholds.items():
        if label not in observed:
            errors.append(
                "acceptance artifact html center crop missing expected centered text band: "
                f"{label}."
            )
            continue
        observed_min_x, observed_max_x, _observed_min_y, _observed_max_y, area = (
            observed[label]
        )
        width = observed_max_x - observed_min_x + 1
        center_x = (observed_min_x + observed_max_x) / 2
        if center_x < min_center_x or center_x > max_center_x:
            errors.append(
                "acceptance artifact html center crop has wrong centered text position: "
                f"{label} center_x={center_x:.1f}, expected "
                f"{min_center_x}..{max_center_x}."
            )
        if width < min_width or width > max_width:
            errors.append(
                "acceptance artifact html center crop has wrong centered text width: "
                f"{label} width={width}, expected {min_width}..{max_width}."
            )
        if area < min_area or area > max_area:
            errors.append(
                "acceptance artifact html center crop has wrong centered text area: "
                f"{label} area={area}, expected {min_area}..{max_area}."
            )
    return errors
