"""Diagram control grid and strip regression cases."""
from __future__ import annotations

try:
    from scripts.release.dod_config_geometry_b import *
except ModuleNotFoundError:
    from dod_config_geometry_b import *

def diagram_control_selftest_failures(api: dict[str, object]) -> list[str]:
    failures: list[str] = []
    icon_grid_errors = api["acceptance_artifact_diagram_control_icon_grid_errors_from_values"](
        {
            "pan-up": 30.0,
            "zoom-in": 75.0,
            "pan-left": 32.0,
            "reset-view": 139.0,
            "reset-glyph": 78.0,
            "pan-right": 32.0,
            "trackpad-help": 163.0,
            "pan-down": 32.0,
            "zoom-out": 79.0,
        },
        {
            command: (min_pixels, max_pixels)
            for command, _, _, _, _, min_pixels, max_pixels in (
                REQUIRED_ACCEPTANCE_DIAGRAM_CONTROL_ICON_CELLS
            )
        },
        "target/acceptance/text-regression-crops/diagram-control-icons.png",
    )
    if icon_grid_errors:
        failures.append("acceptance diagram icon scanner must accept expected glyph cells")
    icon_grid_errors = api["acceptance_artifact_diagram_control_icon_grid_errors_from_values"](
        {
            "pan-up": 8.0,
            "zoom-in": 75.0,
            "pan-left": 32.0,
            "reset-view": 139.0,
            "reset-glyph": 78.0,
            "pan-right": 32.0,
            "trackpad-help": 163.0,
            "pan-down": 32.0,
            "zoom-out": 79.0,
        },
        {
            command: (min_pixels, max_pixels)
            for command, _, _, _, _, min_pixels, max_pixels in (
                REQUIRED_ACCEPTANCE_DIAGRAM_CONTROL_ICON_CELLS
            )
        },
        "target/acceptance/text-regression-crops/diagram-control-icons.png",
    )
    if not any("too few bright glyph pixels" in error for error in icon_grid_errors):
        failures.append("acceptance diagram icon scanner must reject missing glyphs")
    icon_grid_errors = api["acceptance_artifact_diagram_control_icon_grid_errors_from_values"](
        {
            "pan-up": 30.0,
            "zoom-in": 75.0,
            "pan-left": 32.0,
            "reset-view": 600.0,
            "reset-glyph": 78.0,
            "pan-right": 32.0,
            "trackpad-help": 163.0,
            "pan-down": 32.0,
            "zoom-out": 79.0,
        },
        {
            command: (min_pixels, max_pixels)
            for command, _, _, _, _, min_pixels, max_pixels in (
                REQUIRED_ACCEPTANCE_DIAGRAM_CONTROL_ICON_CELLS
            )
        },
        "target/acceptance/text-regression-crops/diagram-control-icons.png",
    )
    if not any("too many bright glyph pixels" in error for error in icon_grid_errors):
        failures.append("acceptance diagram icon scanner must reject blocky square glyphs")
    control_strip_errors = (
        api["acceptance_artifact_diagram_control_strip_errors_from_values"](
            {
                "target/kdv-storybook-window-diagram-smoke-hover-reset-view.png:Mermaid top-right control strip": {
                    "pan-up": 20.0,
                    "zoom-in": 63.0,
                    "pan-left": 20.0,
                    "reset-view": 86.0,
                    "reset-glyph": 78.0,
                    "pan-right": 48.0,
                    "trackpad-help": 127.0,
                    "pan-down": 38.0,
                    "zoom-out": 74.0,
                },
            },
            {
                "target/kdv-storybook-window-diagram-smoke-hover-reset-view.png:Mermaid top-right control strip": REQUIRED_ACCEPTANCE_DIAGRAM_CONTROL_STRIP_CELL_THRESHOLDS,
            },
        )
    )
    if control_strip_errors:
        failures.append(
            "acceptance diagram control strip scanner must accept expected right-edge strip"
        )
    control_strip_errors = (
        api["acceptance_artifact_diagram_control_strip_errors_from_values"](
            {
                "target/kdv-storybook-window-diagram-smoke-hover-reset-view.png:Mermaid top-right control strip": {
                    "pan-up": 0.0,
                    "zoom-in": 0.0,
                    "pan-left": 0.0,
                    "reset-view": 0.0,
                    "reset-glyph": 0.0,
                    "pan-right": 0.0,
                    "trackpad-help": 0.0,
                    "pan-down": 0.0,
                    "zoom-out": 0.0,
                },
            },
            {
                "target/kdv-storybook-window-diagram-smoke-hover-reset-view.png:Mermaid top-right control strip": REQUIRED_ACCEPTANCE_DIAGRAM_CONTROL_STRIP_CELL_THRESHOLDS,
            },
        )
    )
    if not any("too few right-edge control pixels" in error for error in control_strip_errors):
        failures.append(
            "acceptance diagram control strip scanner must reject missing right-edge controls"
        )
    if not any("`reset-view`" in error for error in control_strip_errors):
        failures.append(
            "acceptance diagram control strip scanner must reject incomplete controls"
        )
    return failures
