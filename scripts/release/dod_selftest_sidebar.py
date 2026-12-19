"""Sidebar selected-row regression cases."""
from __future__ import annotations

try:
    from scripts.release.dod_config_geometry_a import *
except ModuleNotFoundError:
    from dod_config_geometry_a import *

def sidebar_selftest_failures(api: dict[str, object]) -> list[str]:
    failures: list[str] = []
    sidebar_selected_row_errors = api["acceptance_artifact_sidebar_selected_row_errors_from_values"](
        {
            "target/kdv-storybook-window-sidebar-smoke.png": (
                40,
                491,
                96,
                117,
                9_324,
            ),
            "target/kdv-storybook-window-sidebar-narrow-smoke.png": (
                40,
                491,
                96,
                117,
                9_324,
            ),
            "target/kdv-storybook-window-sidebar-large-smoke.png": (
                40,
                491,
                96,
                117,
                9_324,
            ),
        },
        {
            str(path.relative_to(ROOT)): (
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
                path,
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
            ) in REQUIRED_ACCEPTANCE_SIDEBAR_SELECTED_ROW_BANDS
        },
    )
    if sidebar_selected_row_errors:
        failures.append("acceptance sidebar selected-row scanner must accept expected geometry")
    sidebar_selected_row_errors = api["acceptance_artifact_sidebar_selected_row_errors_from_values"](
        {
            "target/kdv-storybook-window-sidebar-smoke.png": (
                0,
                491,
                96,
                117,
                9_324,
            ),
        },
        {
            str(path.relative_to(ROOT)): (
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
                path,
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
            ) in REQUIRED_ACCEPTANCE_SIDEBAR_SELECTED_ROW_BANDS
        },
    )
    if not any("wrong sidebar selected-row x position" in error for error in sidebar_selected_row_errors):
        failures.append("acceptance sidebar selected-row scanner must reject activity rail overlap")
    sidebar_selected_row_errors = api["acceptance_artifact_sidebar_selected_row_errors_from_values"](
        {
            "target/kdv-storybook-window-sidebar-smoke.png": (
                40,
                180,
                96,
                117,
                4_000,
            ),
        },
        {
            str(path.relative_to(ROOT)): (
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
                path,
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
            ) in REQUIRED_ACCEPTANCE_SIDEBAR_SELECTED_ROW_BANDS
        },
    )
    if not any("wrong sidebar selected-row width" in error for error in sidebar_selected_row_errors):
        failures.append("acceptance sidebar selected-row scanner must reject clipped row width")
    return failures
