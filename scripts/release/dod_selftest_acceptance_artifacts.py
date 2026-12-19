"""Artifact aggregation and acceptance-document regression cases."""
from __future__ import annotations

def acceptance_artifact_selftest_failures(api: dict[str, object], cases: list[tuple[str, str, bool]]) -> list[str]:
    failures: list[str] = []
    aggregated_visual_metric_errors = api["acceptance_artifact_file_errors_from_parts"](
        missing_files=[],
        source_integrity_errors=[],
        manifest_errors=[],
        png_errors=[],
        ppm_errors=[
            "acceptance artifact PPM has wrong dimensions: "
            "target/acceptance/preview-crop-reference/broken.ppm is 640x480, "
            "expected 1280x2400."
        ],
        visual_metric_errors=[
            "acceptance artifact visual metric has too few colors: "
            "target/acceptance/broken.png has 1, expected at least 30."
        ],
        crop_content_errors=[
            "acceptance artifact crop content has too few link-blue pixels: "
            "target/acceptance/text-regression-crops/language-link.png has 20, "
            "expected at least 100."
        ],
        live_theme_errors=[
            "acceptance live artifact did not switch to light theme: "
            "changed_pixels=10 bright_delta=5 dark_delta=3."
        ],
        log_errors=[
            "acceptance log contains forbidden runtime message: "
            "target/acceptance/kdv-storybook-live-acceptance.log matched "
            "`asset job result send failed`."
        ],
        scroll_performance_errors=[
            "acceptance scroll performance exceeded budget: "
            "target/acceptance/kdv-storybook-scroll-performance.txt elapsed_ms=140.000 "
            "budget_ms=130.000."
        ],
        source_freshness_errors=[
            "acceptance artifact is older than required source file(s): "
            "newest source scripts/release/assert-viewer-recovery-dod.py; "
            "stale artifact(s) target/acceptance/kdv-storybook-acceptance-contact-sheet.png."
        ],
        freshness_errors=[],
    )
    if not any("visual metric" in error for error in aggregated_visual_metric_errors):
        failures.append(
            "accepted artifact file scanner must include visual metric errors"
        )
    if not any("crop content" in error for error in aggregated_visual_metric_errors):
        failures.append(
            "accepted artifact file scanner must include crop content errors"
        )
    if not any("live artifact" in error for error in aggregated_visual_metric_errors):
        failures.append("accepted artifact file scanner must include live theme errors")
    if not any("PPM" in error for error in aggregated_visual_metric_errors):
        failures.append("accepted artifact file scanner must include PPM errors")
    if not any("forbidden runtime message" in error for error in aggregated_visual_metric_errors):
        failures.append("accepted artifact file scanner must include log errors")
    if not any("scroll performance" in error for error in aggregated_visual_metric_errors):
        failures.append(
            "accepted artifact file scanner must include scroll performance errors"
        )
    if not any("older than required source file" in error for error in aggregated_visual_metric_errors):
        failures.append(
            "accepted artifact file scanner must include source freshness errors"
        )
    for name, document, should_error in cases:
        has_error = bool(api["storybook_acceptance_errors"](document, verify_artifact_files=False))
        if has_error != should_error:
            failures.append(
                f"{name}: expected error={should_error}, got error={has_error}"
            )
    current_acceptance_errors = api["storybook_acceptance_errors"](
        api["current_acceptance_document_as_accepted_for_contract_check"](),
        verify_artifact_files=False,
    )
    if current_acceptance_errors:
        failures.append(
            "current storybook-user-acceptance.md must be internally consistent when "
            "mechanically marked accepted: "
            + "; ".join(current_acceptance_errors[:5])
        )
    return failures
