"""Storybook acceptance DoD configuration."""
from __future__ import annotations

import re

try:
    from scripts.release.dod_config_core import *
    from scripts.release.dod_config_paths import *
    from scripts.release.dod_config_metrics import *
    from scripts.release.dod_config_geometry_b import *
except ModuleNotFoundError:
    from dod_config_core import *
    from dod_config_paths import *
    from dod_config_metrics import *
    from dod_config_geometry_b import *
REQUIRED_ACCEPTANCE_REFERENCE_CONTENT_METRICS = (
    (
        ROOT
        / "target/acceptance/text-regression-crops/reference-comparison/sample-top-reference.png",
        100,
        0,
    ),
    (
        ROOT
        / "target/acceptance/text-regression-crops/reference-comparison/sample-top-candidate.png",
        100,
        0,
    ),
    (
        ROOT
        / "target/acceptance/text-regression-crops/reference-comparison/sample-diagrams-reference.png",
        0,
        1000,
    ),
    (
        ROOT
        / "target/acceptance/text-regression-crops/reference-comparison/sample-diagrams-candidate.png",
        0,
        1000,
    ),
)
REQUIRED_ACCEPTANCE_REFERENCE_EDGE_RATIO_METRICS = (
    (
        ROOT
        / "target/acceptance/preview-crop-reference/katana_sample_diagrams_md-preview-crop_reference.ppm",
        ROOT
        / "target/acceptance/preview-crop-reference/katana_sample_diagrams_md-preview-crop_preview.ppm",
        "sample diagrams full-resolution SVG edge ratio",
        "1280x920+0+250",
        0.95,
    ),
    (
        ROOT
        / "target/acceptance/preview-crop-reference/katana_sample_diagrams_md-preview-crop_reference.ppm",
        ROOT
        / "target/acceptance/preview-crop-reference/katana_sample_diagrams_md-preview-crop_preview.ppm",
        "sample diagrams flowchart SVG edge ratio",
        "500x500+300+300",
        0.95,
    ),
    (
        ROOT
        / "target/acceptance/preview-crop-reference/katana_sample_diagrams_md-preview-crop_reference.ppm",
        ROOT
        / "target/acceptance/preview-crop-reference/katana_sample_diagrams_md-preview-crop_preview.ppm",
        "sample diagrams sequence SVG edge ratio",
        "900x480+190+1180",
        0.95,
    ),
)
REQUIRED_LIVE_ACCEPTANCE_THEME_SWITCH = (
    ROOT / "target/acceptance/kdv-storybook-live-interactive.png",
    ROOT / "target/acceptance/kdv-storybook-live-light-toggle.png",
    100_000,
    100_000,
    50_000,
)
REQUIRED_LIVE_ACCEPTANCE_WINDOW_SCREENSHOT_SIZE = (
    (ROOT / "target/acceptance/kdv-storybook-live-interactive.png", 2560, 1864),
    (ROOT / "target/acceptance/kdv-storybook-live-light-toggle.png", 2560, 1864),
)
REQUIRED_LIVE_ACCEPTANCE_INTERACTIVE_CONTENT = (
    ROOT / "target/acceptance/kdv-storybook-live-interactive.png",
    "live interactive initial content",
    "2560x1760+0+100",
    20_000,
    128,
)
REQUIRED_LIVE_ACCEPTANCE_LIGHT_TEXT_CONTRAST = (
    ROOT / "target/acceptance/kdv-storybook-live-light-toggle.png",
    "live light viewer content",
    "1500x1500+1480+320",
    1_500_000,
    20_000,
    0.90,
)
REQUIRED_ACCEPTANCE_LOG_FORBIDDEN_PATTERNS = (
    re.compile(r"asset job result send failed"),
    re.compile(r"sending on a closed channel"),
    re.compile(r"thread '.*' panicked"),
    re.compile(r"panicked at "),
)
REQUIRED_ACCEPTANCE_LOG_MARKERS = (
    "storybook live acceptance headless artifact ready",
    "storybook live acceptance interactive content ready",
    "storybook live acceptance clicked dark toggle",
    "storybook live acceptance theme switch verified",
)
REQUIRED_SCROLL_PERFORMANCE_VALUES = {
    "scenario": "large_loaded_diagram_wheel_present",
    "fixture": "katana/sample_drawio_performance.md",
    "full_preview_redraw_fallback_count": "0",
}
