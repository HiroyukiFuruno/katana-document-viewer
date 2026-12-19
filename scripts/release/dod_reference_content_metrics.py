"""Reference image content and edge-density metrics."""
from __future__ import annotations

import pathlib

try:
    from scripts.release.dod_config_reference import *
    from scripts.release.dod_image_metrics import *
except ModuleNotFoundError:
    from dod_config_reference import *
    from dod_image_metrics import *

def acceptance_artifact_reference_content_errors(magick: str) -> list[str]:
    observed = {
        str(path.relative_to(ROOT)): acceptance_artifact_reference_content_values(
            magick, path
        )
        for path, *_ in REQUIRED_ACCEPTANCE_REFERENCE_CONTENT_METRICS
        if path.is_file() and path.stat().st_size > 0
    }
    thresholds = {
        str(path.relative_to(ROOT)): (min_blue_pixels, min_edge_pixels)
        for path, min_blue_pixels, min_edge_pixels in (
            REQUIRED_ACCEPTANCE_REFERENCE_CONTENT_METRICS
        )
    }
    return acceptance_artifact_reference_content_errors_from_values(
        observed, thresholds
    )


def acceptance_artifact_reference_edge_ratio_errors(magick: str) -> list[str]:
    observed: dict[str, tuple[float, float]] = {}
    for reference, candidate, label, crop_geometry, _min_ratio in (
        REQUIRED_ACCEPTANCE_REFERENCE_EDGE_RATIO_METRICS
    ):
        if (
            reference.is_file()
            and reference.stat().st_size > 0
            and candidate.is_file()
            and candidate.stat().st_size > 0
        ):
            observed[label] = (
                acceptance_artifact_reference_edge_pixels(
                    magick, reference, crop_geometry
                ),
                acceptance_artifact_reference_edge_pixels(
                    magick, candidate, crop_geometry
                ),
            )
    thresholds = {
        label: min_ratio
        for _reference, _candidate, label, _crop_geometry, min_ratio in (
            REQUIRED_ACCEPTANCE_REFERENCE_EDGE_RATIO_METRICS
        )
    }
    return acceptance_artifact_reference_edge_ratio_errors_from_values(
        observed, thresholds
    )


def acceptance_artifact_reference_content_values(
    magick: str, path: pathlib.Path
) -> tuple[float, float]:
    blue_pixels = magick_float(
        magick,
        [
            str(path),
            "-alpha",
            "off",
            "-fx",
            "(b > r + 0.08 && b > g + 0.02 && b > 0.35) ? 1 : 0",
            "-format",
            "%[fx:mean*w*h]",
            "info:",
        ],
    )
    edge_pixels = magick_float(
        magick,
        [
            str(path),
            "-alpha",
            "off",
            "-edge",
            "1",
            "-colorspace",
            "Gray",
            "-threshold",
            "10%",
            "-format",
            "%[fx:mean*w*h]",
            "info:",
        ],
    )
    return (blue_pixels, edge_pixels)


def acceptance_artifact_reference_edge_pixels(
    magick: str, path: pathlib.Path, crop_geometry: str
) -> float:
    args = [str(path)]
    if crop_geometry:
        args.extend(["-crop", crop_geometry, "+repage"])
    args.extend(
        [
            "-alpha",
            "off",
            "-edge",
            "1",
            "-colorspace",
            "Gray",
            "-threshold",
            "10%",
            "-format",
            "%[fx:mean*w*h]",
            "info:",
        ]
    )
    return magick_float(magick, args)




def acceptance_artifact_reference_content_errors_from_values(
    observed: dict[str, tuple[float, float]],
    thresholds: dict[str, tuple[float, float]],
) -> list[str]:
    errors: list[str] = []
    for label, (min_blue_pixels, min_edge_pixels) in thresholds.items():
        if label not in observed:
            continue
        blue_pixels, edge_pixels = observed[label]
        if blue_pixels < min_blue_pixels:
            errors.append(
                "acceptance artifact reference crop has too few link-blue pixels: "
                f"{label} has {blue_pixels:.0f}, expected at least "
                f"{min_blue_pixels:.0f}."
            )
        if edge_pixels < min_edge_pixels:
            errors.append(
                "acceptance artifact reference crop has too few SVG/diagram edge pixels: "
                f"{label} has {edge_pixels:.0f}, expected at least "
                f"{min_edge_pixels:.0f}."
            )
    return errors


def acceptance_artifact_reference_edge_ratio_errors_from_values(
    observed: dict[str, tuple[float, float]], thresholds: dict[str, float]
) -> list[str]:
    errors: list[str] = []
    for label, min_ratio in thresholds.items():
        if label not in observed:
            continue
        reference_edges, candidate_edges = observed[label]
        if reference_edges <= 0:
            errors.append(
                "acceptance artifact reference crop has invalid SVG/diagram edge baseline: "
                f"{label} reference_edges={reference_edges:.0f}."
            )
            continue
        ratio = candidate_edges / reference_edges
        if ratio < min_ratio:
            errors.append(
                "acceptance artifact reference crop SVG/diagram edge ratio too low: "
                f"{label} candidate_edges={candidate_edges:.0f} "
                f"reference_edges={reference_edges:.0f} ratio={ratio:.3f}, "
                f"expected at least {min_ratio:.3f}."
            )
    return errors
