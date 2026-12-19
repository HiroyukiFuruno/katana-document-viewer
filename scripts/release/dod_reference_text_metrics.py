"""Reference-versus-candidate text contrast metrics."""
from __future__ import annotations

import pathlib

try:
    from scripts.release.dod_config_reference import *
    from scripts.release.dod_image_metrics import *
except ModuleNotFoundError:
    from dod_config_reference import *
    from dod_image_metrics import *

def acceptance_artifact_reference_text_contrast_errors(magick: str) -> list[str]:
    observed: dict[str, tuple[int, int, float]] = {}
    for (
        reference,
        candidate,
        label,
        dark_threshold,
        *_,
    ) in REQUIRED_ACCEPTANCE_REFERENCE_TEXT_CONTRAST_METRICS:
        if (
            reference.is_file()
            and reference.stat().st_size > 0
            and candidate.is_file()
            and candidate.stat().st_size > 0
        ):
            observed[label] = acceptance_artifact_reference_text_contrast_values(
                magick, reference, candidate, dark_threshold
            )
    thresholds = {
        label: (min_reference_dark_pixels, min_candidate_dark_pixels, min_dark_ratio)
        for (
            _reference,
            _candidate,
            label,
            _dark_threshold,
            min_reference_dark_pixels,
            min_candidate_dark_pixels,
            min_dark_ratio,
        ) in REQUIRED_ACCEPTANCE_REFERENCE_TEXT_CONTRAST_METRICS
    }
    return acceptance_artifact_reference_text_contrast_errors_from_values(
        observed, thresholds
    )


def acceptance_artifact_reference_text_contrast_values(
    magick: str,
    reference: pathlib.Path,
    candidate: pathlib.Path,
    dark_threshold: float,
) -> tuple[int, int, float]:
    reference_dark_pixels = acceptance_artifact_dark_pixel_count(
        magick, reference, dark_threshold
    )
    candidate_dark_pixels = acceptance_artifact_dark_pixel_count(
        magick, candidate, dark_threshold
    )
    if reference_dark_pixels <= 0:
        return (reference_dark_pixels, candidate_dark_pixels, 0.0)
    return (
        reference_dark_pixels,
        candidate_dark_pixels,
        candidate_dark_pixels / reference_dark_pixels,
    )




def acceptance_artifact_reference_text_contrast_errors_from_values(
    observed: dict[str, tuple[int, int, float]],
    thresholds: dict[str, tuple[int, int, float]],
) -> list[str]:
    errors: list[str] = []
    for label, (
        min_reference_dark_pixels,
        min_candidate_dark_pixels,
        min_dark_ratio,
    ) in thresholds.items():
        if label not in observed:
            continue
        reference_dark_pixels, candidate_dark_pixels, dark_ratio = observed[label]
        if reference_dark_pixels < min_reference_dark_pixels:
            errors.append(
                "acceptance artifact reference text contrast has too few reference dark text pixels: "
                f"{label} reference_dark_pixels={reference_dark_pixels}, "
                f"expected at least {min_reference_dark_pixels}."
            )
        if candidate_dark_pixels < min_candidate_dark_pixels:
            errors.append(
                "acceptance artifact reference text contrast has too few candidate dark text pixels: "
                f"{label} candidate_dark_pixels={candidate_dark_pixels}, "
                f"expected at least {min_candidate_dark_pixels}."
            )
        if dark_ratio < min_dark_ratio:
            errors.append(
                "acceptance artifact reference text contrast ratio too low: "
                f"{label} dark_ratio={dark_ratio:.3f}, "
                f"expected at least {min_dark_ratio:.3f}."
            )
    return errors
