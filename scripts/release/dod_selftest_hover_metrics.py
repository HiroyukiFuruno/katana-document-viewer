"""Hover highlight metric regression cases."""
from __future__ import annotations

try:
    from scripts.release.dod_config_geometry_a import *
except ModuleNotFoundError:
    from dod_config_geometry_a import *

def hover_metric_selftest_failures(api: dict[str, object]) -> list[str]:
    failures: list[str] = []
    hover_highlight_errors = api["acceptance_artifact_hover_highlight_errors_from_values"](
        {
            "target/kdv-storybook-window-hover-smoke.png -> "
            "target/kdv-storybook-window-hover-smoke-hover.png": (
                516,
                1263,
                81,
                112,
                23_936,
            ),
        },
        {
            f"{before.relative_to(ROOT)} -> {after.relative_to(ROOT)}": (
                min_x,
                max_x,
                min_y,
                max_y,
                min_width,
                max_width,
                min_height,
                max_height,
                min_area,
                max_area,
            )
            for (
                before,
                after,
                min_x,
                max_x,
                min_y,
                max_y,
                min_width,
                max_width,
                min_height,
                max_height,
                min_area,
                max_area,
            ) in REQUIRED_ACCEPTANCE_HOVER_HIGHLIGHT_BANDS
        },
    )
    if hover_highlight_errors:
        failures.append("acceptance hover highlight scanner must accept expected geometry")
    hover_highlight_errors = api["acceptance_artifact_hover_highlight_errors_from_values"](
        {
            "target/kdv-storybook-window-hover-smoke.png -> "
            "target/kdv-storybook-window-hover-smoke-hover.png": (
                516,
                1263,
                81,
                180,
                60_000,
            ),
        },
        {
            f"{before.relative_to(ROOT)} -> {after.relative_to(ROOT)}": (
                min_x,
                max_x,
                min_y,
                max_y,
                min_width,
                max_width,
                min_height,
                max_height,
                min_area,
                max_area,
            )
            for (
                before,
                after,
                min_x,
                max_x,
                min_y,
                max_y,
                min_width,
                max_width,
                min_height,
                max_height,
                min_area,
                max_area,
            ) in REQUIRED_ACCEPTANCE_HOVER_HIGHLIGHT_BANDS
        },
    )
    if not any("wrong hover highlight y position" in error for error in hover_highlight_errors):
        failures.append("acceptance hover highlight scanner must reject body-covering highlight")
    hover_highlight_errors = api["acceptance_artifact_hover_highlight_errors_from_values"](
        {
            "target/kdv-storybook-window-hover-smoke.png -> "
            "target/kdv-storybook-window-hover-smoke-hover.png": (
                516,
                700,
                81,
                112,
                8_000,
            ),
        },
        {
            f"{before.relative_to(ROOT)} -> {after.relative_to(ROOT)}": (
                min_x,
                max_x,
                min_y,
                max_y,
                min_width,
                max_width,
                min_height,
                max_height,
                min_area,
                max_area,
            )
            for (
                before,
                after,
                min_x,
                max_x,
                min_y,
                max_y,
                min_width,
                max_width,
                min_height,
                max_height,
                min_area,
                max_area,
            ) in REQUIRED_ACCEPTANCE_HOVER_HIGHLIGHT_BANDS
        },
    )
    if not any("wrong hover highlight width" in error for error in hover_highlight_errors):
        failures.append("acceptance hover highlight scanner must reject narrow highlight")
    return failures
