"""Live acceptance window and interactive-content metrics."""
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

def acceptance_artifact_live_window_size_errors(magick: str) -> list[str]:
    observed: dict[str, tuple[int, int]] = {}
    expected: dict[str, tuple[int, int]] = {}
    for path, expected_width, expected_height in REQUIRED_LIVE_ACCEPTANCE_WINDOW_SCREENSHOT_SIZE:
        if not path.is_file() or path.stat().st_size == 0:
            continue
        size = magick_identify_size(magick, path)
        if size is not None:
            observed[str(path.relative_to(ROOT))] = size
        expected[str(path.relative_to(ROOT))] = (expected_width, expected_height)
    return acceptance_artifact_live_window_size_errors_from_values(observed, expected)


def acceptance_artifact_live_window_size_errors_from_values(
    observed: dict[str, tuple[int, int]],
    expected: dict[str, tuple[int, int]],
) -> list[str]:
    errors: list[str] = []
    for label, expected_size in expected.items():
        actual_size = observed.get(label)
        if actual_size is None:
            continue
        if actual_size != expected_size:
            errors.append(
                "acceptance live artifact must use the expected headless canvas size: "
                f"{label} is {actual_size[0]}x{actual_size[1]}, expected "
                f"{expected_size[0]}x{expected_size[1]}."
            )
    return errors


def acceptance_artifact_live_interactive_content_errors(magick: str) -> list[str]:
    (
        path,
        label,
        crop_geometry,
        min_bright_content_pixels,
        min_unique_colors,
    ) = REQUIRED_LIVE_ACCEPTANCE_INTERACTIVE_CONTENT
    if not path.is_file() or path.stat().st_size == 0:
        return []
    observed = acceptance_artifact_live_interactive_content_values(
        magick, path, crop_geometry
    )
    return acceptance_artifact_live_interactive_content_errors_from_values(
        observed,
        (min_bright_content_pixels, min_unique_colors),
        f"{path_label(path)}:{label}",
    )


def acceptance_artifact_live_interactive_content_values(
    magick: str, path: pathlib.Path, crop_geometry: str
) -> tuple[float, float]:
    bright_content_pixels = magick_float(
        magick,
        [
            str(path),
            "-crop",
            crop_geometry,
            "-alpha",
            "off",
            "-fx",
            "((0.299*r + 0.587*g + 0.114*b) > 0.550) ? 1 : 0",
            "-format",
            "%[fx:mean*w*h]",
            "info:",
        ],
    )
    unique_colors = magick_float(
        magick,
        [
            str(path),
            "-crop",
            crop_geometry,
            "-alpha",
            "off",
            "-format",
            "%k",
            "info:",
        ],
    )
    return (bright_content_pixels, unique_colors)


def acceptance_artifact_live_interactive_content_errors_from_values(
    observed: tuple[float, float],
    thresholds: tuple[float, float],
    label: str,
) -> list[str]:
    bright_content_pixels, unique_colors = observed
    min_bright_content_pixels, min_unique_colors = thresholds
    errors: list[str] = []
    if bright_content_pixels < min_bright_content_pixels:
        errors.append(
            "acceptance live interactive artifact has too few bright content pixels: "
            f"{label} has {bright_content_pixels:.0f}, expected at least "
            f"{min_bright_content_pixels:.0f}."
        )
    if unique_colors < min_unique_colors:
        errors.append(
            "acceptance live interactive artifact has too few unique colors: "
            f"{label} has {unique_colors:.0f}, expected at least "
            f"{min_unique_colors:.0f}."
        )
    return errors
