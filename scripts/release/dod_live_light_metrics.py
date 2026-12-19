"""Live acceptance light-text metrics."""
from __future__ import annotations

import pathlib

try:
    from scripts.release.dod_artifact_manifest import path_label
    from scripts.release.dod_config_live import *
    from scripts.release.dod_image_metrics import *
except ModuleNotFoundError:
    from dod_artifact_manifest import path_label
    from dod_config_live import *
    from dod_image_metrics import *

def acceptance_artifact_live_light_text_errors(magick: str) -> list[str]:
    (
        path,
        label,
        crop_geometry,
        min_bright_background_pixels,
        min_dark_text_pixels,
        min_mean_luminance,
    ) = REQUIRED_LIVE_ACCEPTANCE_LIGHT_TEXT_CONTRAST
    if not path.is_file() or path.stat().st_size == 0:
        return []
    observed = acceptance_artifact_live_light_text_values(magick, path, crop_geometry)
    return acceptance_artifact_live_light_text_errors_from_values(
        observed,
        (
            min_bright_background_pixels,
            min_dark_text_pixels,
            min_mean_luminance,
        ),
        f"{path_label(path)}:{label}",
    )


def acceptance_artifact_live_light_text_values(
    magick: str, path: pathlib.Path, crop_geometry: str
) -> tuple[float, float, float]:
    bright_background_pixels = magick_float(
        magick,
        [
            str(path),
            "-crop",
            crop_geometry,
            "-alpha",
            "off",
            "-fx",
            "((0.299*r + 0.587*g + 0.114*b) > 0.940) ? 1 : 0",
            "-format",
            "%[fx:mean*w*h]",
            "info:",
        ],
    )
    dark_text_pixels = magick_float(
        magick,
        [
            str(path),
            "-crop",
            crop_geometry,
            "-alpha",
            "off",
            "-fx",
            "((0.299*r + 0.587*g + 0.114*b) < 0.300) ? 1 : 0",
            "-format",
            "%[fx:mean*w*h]",
            "info:",
        ],
    )
    mean_luminance = magick_float(
        magick,
        [
            str(path),
            "-crop",
            crop_geometry,
            "-colorspace",
            "Gray",
            "-format",
            "%[fx:mean]",
            "info:",
        ],
    )
    return (bright_background_pixels, dark_text_pixels, mean_luminance)


def acceptance_artifact_live_light_text_errors_from_values(
    observed: tuple[float, float, float],
    thresholds: tuple[float, float, float],
    label: str,
) -> list[str]:
    bright_background_pixels, dark_text_pixels, mean_luminance = observed
    (
        min_bright_background_pixels,
        min_dark_text_pixels,
        min_mean_luminance,
    ) = thresholds
    errors: list[str] = []
    if bright_background_pixels < min_bright_background_pixels:
        errors.append(
            "acceptance live light artifact has too few bright background pixels: "
            f"{label} has {bright_background_pixels:.0f}, expected at least "
            f"{min_bright_background_pixels:.0f}."
        )
    if dark_text_pixels < min_dark_text_pixels:
        errors.append(
            "acceptance live light artifact has too few dark text pixels: "
            f"{label} has {dark_text_pixels:.0f}, expected at least "
            f"{min_dark_text_pixels:.0f}."
        )
    if mean_luminance < min_mean_luminance:
        errors.append(
            "acceptance live light artifact viewer crop is not light enough: "
            f"{label} mean_luminance={mean_luminance:.3f}, expected at least "
            f"{min_mean_luminance:.3f}."
        )
    return errors
