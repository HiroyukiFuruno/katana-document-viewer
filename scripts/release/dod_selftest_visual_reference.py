"""Visual, reference-diff, and crop-content regression cases."""
from __future__ import annotations

def visual_reference_selftest_failures(api: dict[str, object]) -> list[str]:
    failures: list[str] = []
    visual_metric_errors = api["acceptance_artifact_visual_metric_errors_from_values"](
        {
            "target/acceptance/text-regression-crops/reference-comparison/sample-top-reference.png": (
                20,
                0.92,
                0.23,
            )
        },
        {
            "target/acceptance/text-regression-crops/reference-comparison/sample-top-reference.png": (
                300,
                0.75,
                0.98,
                0.10,
                0.35,
            )
        },
    )
    if not any("too few colors" in error for error in visual_metric_errors):
        failures.append("acceptance visual metric scanner must reject weak review crops")
    visual_metric_errors = api["acceptance_artifact_visual_metric_errors_from_values"](
        {
            "target/acceptance/text-regression-crops/reference-comparison/sample-top-reference.png": (
                320,
                0.99,
                0.23,
            )
        },
        {
            "target/acceptance/text-regression-crops/reference-comparison/sample-top-reference.png": (
                300,
                0.75,
                0.98,
                0.10,
                0.35,
            )
        },
    )
    if not any("mean out of range" in error for error in visual_metric_errors):
        failures.append("acceptance visual metric scanner must reject blank-like crops")
    reference_pair_diff_errors = (
        api["acceptance_artifact_reference_pair_diff_errors_from_values"](
            {
                "sample top text/link reference pair": (
                    0.080,
                    0.090,
                    0.120,
                )
            },
            {
                "sample top text/link reference pair": (
                    0.035,
                    0.130,
                    0.160,
                )
            },
        )
    )
    if not any("diff mean too high" in error for error in reference_pair_diff_errors):
        failures.append("acceptance reference pair scanner must reject high mean diff")
    reference_pair_diff_errors = (
        api["acceptance_artifact_reference_pair_diff_errors_from_values"](
            {
                "sample diagrams SVG reference pair": (
                    0.010,
                    0.060,
                    0.140,
                )
            },
            {
                "sample diagrams SVG reference pair": (
                    0.015,
                    0.080,
                    0.100,
                )
            },
        )
    )
    if not any("changed ratio too high" in error for error in reference_pair_diff_errors):
        failures.append(
            "acceptance reference pair scanner must reject high changed ratio"
        )
    reference_text_contrast_errors = (
        api["acceptance_artifact_reference_text_contrast_errors_from_values"](
            {
                "sample top text/link dark text contrast": (18_437, 17_566, 0.953),
            },
            {
                "sample top text/link dark text contrast": (18_000, 17_000, 0.930),
            },
        )
    )
    if reference_text_contrast_errors:
        failures.append(
            "acceptance reference text contrast scanner must accept expected dark text ratio"
        )
    reference_text_contrast_errors = (
        api["acceptance_artifact_reference_text_contrast_errors_from_values"](
            {
                "sample top text/link dark text contrast": (18_437, 16_200, 0.879),
            },
            {
                "sample top text/link dark text contrast": (18_000, 17_000, 0.930),
            },
        )
    )
    if not any(
        "candidate dark text pixels" in error
        for error in reference_text_contrast_errors
    ):
        failures.append(
            "acceptance reference text contrast scanner must reject faint candidate text"
        )
    if not any("contrast ratio too low" in error for error in reference_text_contrast_errors):
        failures.append(
            "acceptance reference text contrast scanner must reject low dark text ratio"
        )
    crop_content_errors = api["acceptance_artifact_crop_content_errors_from_values"](
        {
            "target/acceptance/text-regression-crops/language-link.png": (
                90,
                350.0,
                20.0,
            )
        },
        {
            "target/acceptance/text-regression-crops/language-link.png": (
                80,
                300.0,
                100.0,
            )
        },
    )
    if not any("link-blue pixels" in error for error in crop_content_errors):
        failures.append("acceptance crop content scanner must reject missing link underline")
    return failures
