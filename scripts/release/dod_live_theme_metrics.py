"""Live acceptance theme metrics."""
from __future__ import annotations

import pathlib

try:
    from scripts.release.dod_artifact_manifest import path_label
    from scripts.release.dod_artifact_raster import magick_binary
    from scripts.release.dod_config_live import *
    from scripts.release.dod_image_metrics import *
except ModuleNotFoundError:
    from dod_artifact_manifest import path_label
    from dod_artifact_raster import magick_binary
    from dod_config_live import *
    from dod_image_metrics import *

def acceptance_artifact_live_theme_errors() -> list[str]:
    magick = magick_binary()
    if magick is None:
        return ["acceptance live artifact theme switch check requires ImageMagick `magick`."]
    (
        before,
        after,
        min_changed_pixels,
        min_bright_delta,
        min_dark_delta,
    ) = REQUIRED_LIVE_ACCEPTANCE_THEME_SWITCH
    if (
        not before.is_file()
        or before.stat().st_size == 0
        or not after.is_file()
        or after.stat().st_size == 0
    ):
        return []
    label = f"{path_label(before)} -> {path_label(after)}"
    values = acceptance_artifact_live_theme_values(magick, before, after)
    return acceptance_artifact_live_theme_errors_from_values(
        values,
        (min_changed_pixels, min_bright_delta, min_dark_delta),
        label,
    )


def acceptance_artifact_live_theme_values(
    magick: str, before: pathlib.Path, after: pathlib.Path
) -> tuple[float, float, float]:
    before_size = magick_identify_size(magick, before)
    after_size = magick_identify_size(magick, after)
    if before_size is None or after_size is None or before_size != after_size:
        return (0.0, 0.0, 0.0)
    changed_pixels = magick_float(
        magick,
        [
            str(before),
            str(after),
            "-alpha",
            "off",
            "-compose",
            "difference",
            "-composite",
            "-fx",
            "((r + g + b) > 0.118) ? 1 : 0",
            "-format",
            "%[fx:mean*w*h]",
            "info:",
        ],
    )
    before_bright = acceptance_artifact_luminance_count(magick, before, ">", 0.902)
    after_bright = acceptance_artifact_luminance_count(magick, after, ">", 0.902)
    before_dark = acceptance_artifact_luminance_count(magick, before, "<", 0.157)
    after_dark = acceptance_artifact_luminance_count(magick, after, "<", 0.157)
    return (changed_pixels, after_bright - before_bright, before_dark - after_dark)




def acceptance_artifact_live_theme_errors_from_values(
    observed: tuple[float, float, float],
    thresholds: tuple[float, float, float],
    label: str,
) -> list[str]:
    changed_pixels, bright_delta, dark_delta = observed
    min_changed_pixels, min_bright_delta, min_dark_delta = thresholds
    if (
        changed_pixels >= min_changed_pixels
        and bright_delta >= min_bright_delta
        and dark_delta >= min_dark_delta
    ):
        return []
    return [
        "acceptance live artifact did not switch to light theme: "
        f"{label} changed_pixels={changed_pixels:.0f}, "
        f"bright_delta={bright_delta:.0f}, dark_delta={dark_delta:.0f}, "
        f"expected changed_pixels>={min_changed_pixels:.0f}, "
        f"bright_delta>={min_bright_delta:.0f}, dark_delta>={min_dark_delta:.0f}."
    ]
