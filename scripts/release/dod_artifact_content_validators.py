"""Artifact log, scroll, crop-content, and changed-pixel validators."""
from __future__ import annotations

try:
    from scripts.release.dod_config_metrics import *
    from scripts.release.dod_config_reference import *
except ModuleNotFoundError:
    from dod_config_metrics import *
    from dod_config_reference import *

def acceptance_artifact_log_errors() -> list[str]:
    log = ROOT / "target/acceptance/kdv-storybook-live-acceptance.log"
    if not log.is_file() or log.stat().st_size == 0:
        return [
            "acceptance log is missing or empty: "
            "target/acceptance/kdv-storybook-live-acceptance.log."
        ]
    return acceptance_artifact_log_errors_from_text(
        str(log.relative_to(ROOT)),
        log.read_text(encoding="utf-8", errors="replace"),
    )


def acceptance_artifact_log_errors_from_text(label: str, text: str) -> list[str]:
    errors: list[str] = []
    for marker in REQUIRED_ACCEPTANCE_LOG_MARKERS:
        if marker not in text:
            errors.append(
                "acceptance log is missing required marker: "
                f"{label} missing `{marker}`."
            )
    for pattern in REQUIRED_ACCEPTANCE_LOG_FORBIDDEN_PATTERNS:
        if pattern.search(text):
            errors.append(
                "acceptance log contains forbidden runtime message: "
                f"{label} matched `{pattern.pattern}`."
            )
    return errors


def acceptance_artifact_scroll_performance_errors() -> list[str]:
    artifact = ROOT / "target/acceptance/kdv-storybook-scroll-performance.txt"
    if not artifact.is_file() or artifact.stat().st_size == 0:
        return []
    return acceptance_artifact_scroll_performance_errors_from_text(
        str(artifact.relative_to(ROOT)),
        artifact.read_text(encoding="utf-8", errors="replace"),
    )


def acceptance_artifact_scroll_performance_errors_from_text(
    label: str, text: str
) -> list[str]:
    values: dict[str, str] = {}
    for line in text.splitlines():
        if "=" not in line:
            continue
        key, value = line.split("=", 1)
        values[key.strip()] = value.strip()

    errors: list[str] = []
    for key, expected in REQUIRED_SCROLL_PERFORMANCE_VALUES.items():
        actual = values.get(key)
        if actual != expected:
            if key == "full_preview_redraw_fallback_count":
                errors.append(
                    "acceptance scroll performance has full preview redraw fallback: "
                    f"{label} {key}={actual!r}, expected {expected!r}."
                )
            else:
                errors.append(
                    "acceptance scroll performance has unexpected value: "
                    f"{label} {key}={actual!r}, expected {expected!r}."
                )

    try:
        elapsed_ms = float(values["elapsed_ms"])
        budget_ms = float(values["budget_ms"])
    except (KeyError, ValueError) as error:
        errors.append(
            f"acceptance scroll performance is missing numeric budget data: {label} {error}."
        )
        return errors

    if elapsed_ms > budget_ms:
        errors.append(
            "acceptance scroll performance exceeded budget: "
            f"{label} elapsed_ms={elapsed_ms:.3f} budget_ms={budget_ms:.3f}."
        )
    return errors


def acceptance_artifact_crop_content_errors_from_values(
    observed: dict[str, tuple[int, float, float]],
    thresholds: dict[str, tuple[int, float, float]],
) -> list[str]:
    errors: list[str] = []
    for label, (min_colors, min_bright_pixels, min_blue_pixels) in thresholds.items():
        if label not in observed:
            continue
        colors, bright_pixels, blue_pixels = observed[label]
        if colors < min_colors:
            errors.append(
                "acceptance artifact crop content has too few unique colors: "
                f"{label} has {colors}, expected at least {min_colors}."
            )
        if bright_pixels < min_bright_pixels:
            errors.append(
                "acceptance artifact crop content has too few bright text pixels: "
                f"{label} has {bright_pixels:.0f}, expected at least "
                f"{min_bright_pixels:.0f}."
            )
        if blue_pixels < min_blue_pixels:
            errors.append(
                "acceptance artifact crop content has too few link-blue pixels: "
                f"{label} has {blue_pixels:.0f}, expected at least "
                f"{min_blue_pixels:.0f}."
            )
    return errors


def acceptance_artifact_changed_pixels_errors_from_values(
    observed: dict[tuple[str, str], float],
    thresholds: dict[tuple[str, str], float],
) -> list[str]:
    errors: list[str] = []
    for pair, min_changed_pixels in thresholds.items():
        if pair not in observed:
            continue
        changed_pixels = observed[pair]
        if changed_pixels < min_changed_pixels:
            before, after = pair
            errors.append(
                "acceptance artifact crop content has too few changed pixels: "
                f"{before} -> {after} has {changed_pixels:.0f}, expected at least "
                f"{min_changed_pixels:.0f}."
            )
    return errors
