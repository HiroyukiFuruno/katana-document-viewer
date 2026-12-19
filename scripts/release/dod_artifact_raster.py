"""Raster artifact dimensions and visual-metric checks."""
from __future__ import annotations

import os
import pathlib
import shutil
import subprocess

try:
    from scripts.release.dod_image_metrics import acceptance_artifact_visual_metric_errors_from_values
    from scripts.release.dod_artifact_dimensions import *
    from scripts.release.dod_config_metrics import *
    from scripts.release.dod_config_raster import *
except ModuleNotFoundError:
    from dod_image_metrics import acceptance_artifact_visual_metric_errors_from_values
    from dod_artifact_dimensions import *
    from dod_config_metrics import *
    from dod_config_raster import *


def acceptance_artifact_png_errors() -> list[str]:
    errors: list[str] = []
    for path, min_width, min_height in REQUIRED_ACCEPTANCE_PNG_ARTIFACTS:
        if not path.is_file() or path.stat().st_size == 0:
            continue
        label = str(path.relative_to(ROOT))
        error = png_dimension_error(
            path.read_bytes(), min_width=min_width, min_height=min_height, label=label
        )
        if error:
            errors.append(error)
    return errors


def acceptance_artifact_ppm_errors() -> list[str]:
    errors: list[str] = []
    for path, expected_width, expected_height in REQUIRED_ACCEPTANCE_PPM_ARTIFACTS:
        if not path.is_file() or path.stat().st_size == 0:
            continue
        label = str(path.relative_to(ROOT))
        error = ppm_dimension_error(
            path.read_bytes(),
            expected_width=expected_width,
            expected_height=expected_height,
            label=label,
        )
        if error:
            errors.append(error)
    return errors


def acceptance_artifact_visual_metric_errors() -> list[str]:
    magick = magick_binary()
    if magick is None:
        return ["acceptance artifact visual metric check requires ImageMagick `magick`."]
    observed: dict[str, tuple[int, float, float]] = {}
    for path, *_ in REQUIRED_ACCEPTANCE_VISUAL_METRICS:
        if not path.is_file() or path.stat().st_size == 0:
            continue
        label = str(path.relative_to(ROOT))
        result = subprocess.run(
            acceptance_visual_metric_command(magick, path),
            stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, check=False,
        )
        if result.returncode != 0:
            observed[label] = (0, 0.0, 0.0)
            continue
        parts = result.stdout.strip().split()
        try:
            observed[label] = (int(parts[0]), float(parts[1]), float(parts[2]))
        except (IndexError, ValueError):
            observed[label] = (0, 0.0, 0.0)
    thresholds = {
        str(path.relative_to(ROOT)): (a, b, c, d, e)
        for path, a, b, c, d, e in REQUIRED_ACCEPTANCE_VISUAL_METRICS
    }
    return acceptance_artifact_visual_metric_errors_from_values(observed, thresholds)


def acceptance_visual_metric_command(magick: str, path: pathlib.Path) -> list[str]:
    metric_format = "%k %[fx:mean] %[fx:standard_deviation]"
    if path == ROOT / "target/acceptance/text-regression-crops/table-section.png":
        return [magick, str(path), "-alpha", "off", "-format", metric_format, "info:"]
    return [magick, "identify", "-format", metric_format, str(path)]


def magick_binary() -> str | None:
    if configured := os.environ.get("MAGICK"):
        return configured
    if found := shutil.which("magick"):
        return found
    fallback = pathlib.Path("/opt/homebrew/bin/magick")
    return str(fallback) if fallback.is_file() else None
