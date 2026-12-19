"""Aggregate independently collected acceptance artifact errors."""
from __future__ import annotations

from collections.abc import Callable


def acceptance_artifact_file_errors_from_parts(**parts: list[str]) -> list[str]:
    errors: list[str] = []
    missing_files = parts.pop("missing_files")
    if missing_files:
        errors.append("acceptance artifact file missing or empty: " + ", ".join(missing_files) + ".")
    for key in (
        "source_integrity_errors", "manifest_errors", "png_errors", "ppm_errors",
        "visual_metric_errors", "crop_content_errors", "live_theme_errors", "log_errors",
        "scroll_performance_errors", "source_freshness_errors", "freshness_errors",
    ):
        errors.extend(parts[key])
    return errors


def collect_acceptance_artifact_file_errors(
    checks: dict[str, Callable[[], list[str]]], *, include_source_integrity: bool
) -> list[str]:
    return acceptance_artifact_file_errors_from_parts(
        missing_files=checks["missing"](),
        source_integrity_errors=checks["source_integrity"]() if include_source_integrity else [],
        manifest_errors=checks["manifest"](),
        png_errors=checks["png"](),
        ppm_errors=checks["ppm"](),
        visual_metric_errors=checks["visual"](),
        crop_content_errors=checks["crop"](),
        live_theme_errors=checks["live_theme"](),
        log_errors=checks["log"](),
        scroll_performance_errors=checks["scroll"](),
        source_freshness_errors=checks["source_freshness"](),
        freshness_errors=[],
    )
