"""Reference-versus-candidate pair-difference metrics."""
from __future__ import annotations

import pathlib

try:
    from scripts.release.dod_config_reference import *
    from scripts.release.dod_image_metrics import *
except ModuleNotFoundError:
    from dod_config_reference import *
    from dod_image_metrics import *

def acceptance_artifact_reference_pair_diff_errors(magick: str) -> list[str]:
    observed: dict[str, tuple[float, float, float]] = {}
    for reference, candidate, label, *_ in REQUIRED_ACCEPTANCE_REFERENCE_PAIR_DIFF_METRICS:
        if (
            reference.is_file()
            and reference.stat().st_size > 0
            and candidate.is_file()
            and candidate.stat().st_size > 0
        ):
            observed[label] = acceptance_artifact_reference_pair_diff_values(
                magick, reference, candidate
            )
    thresholds = {
        label: (max_mean, max_standard_deviation, max_changed_ratio)
        for (
            _reference,
            _candidate,
            label,
            max_mean,
            max_standard_deviation,
            max_changed_ratio,
        ) in REQUIRED_ACCEPTANCE_REFERENCE_PAIR_DIFF_METRICS
    }
    return acceptance_artifact_reference_pair_diff_errors_from_values(
        observed, thresholds
    )


def acceptance_artifact_reference_pair_diff_values(
    magick: str, reference: pathlib.Path, candidate: pathlib.Path
) -> tuple[float, float, float]:
    if magick_identify_size(magick, reference) != magick_identify_size(magick, candidate):
        return (1.0, 1.0, 1.0)
    mean = magick_float(
        magick,
        [
            str(reference),
            str(candidate),
            "-alpha",
            "off",
            "-compose",
            "difference",
            "-composite",
            "-colorspace",
            "Gray",
            "-format",
            "%[fx:mean]",
            "info:",
        ],
    )
    standard_deviation = magick_float(
        magick,
        [
            str(reference),
            str(candidate),
            "-alpha",
            "off",
            "-compose",
            "difference",
            "-composite",
            "-colorspace",
            "Gray",
            "-format",
            "%[fx:standard_deviation]",
            "info:",
        ],
    )
    changed_ratio = magick_float(
        magick,
        [
            str(reference),
            str(candidate),
            "-alpha",
            "off",
            "-compose",
            "difference",
            "-composite",
            "-colorspace",
            "Gray",
            "-threshold",
            "6%",
            "-format",
            "%[fx:mean]",
            "info:",
        ],
    )
    return (mean, standard_deviation, changed_ratio)


def acceptance_artifact_reference_pair_diff_errors_from_values(
    observed: dict[str, tuple[float, float, float]],
    thresholds: dict[str, tuple[float, float, float]],
) -> list[str]:
    errors: list[str] = []
    for label, (
        max_mean,
        max_standard_deviation,
        max_changed_ratio,
    ) in thresholds.items():
        if label not in observed:
            continue
        mean, standard_deviation, changed_ratio = observed[label]
        if mean > max_mean:
            errors.append(
                "acceptance artifact reference pair diff mean too high: "
                f"{label} has {mean:.6f}, expected at most {max_mean:.6f}."
            )
        if standard_deviation > max_standard_deviation:
            errors.append(
                "acceptance artifact reference pair diff standard deviation too high: "
                f"{label} has {standard_deviation:.6f}, expected at most "
                f"{max_standard_deviation:.6f}."
            )
        if changed_ratio > max_changed_ratio:
            errors.append(
                "acceptance artifact reference pair changed ratio too high: "
                f"{label} has {changed_ratio:.6f}, expected at most "
                f"{max_changed_ratio:.6f}."
            )
    return errors
