"""Storybook acceptance DoD configuration."""
from __future__ import annotations
try:
    from scripts.release.dod_config_core import *
    from scripts.release.dod_config_paths import *
    from scripts.release.dod_config_raster import *
except ModuleNotFoundError:
    from dod_config_core import *
    from dod_config_paths import *
    from dod_config_raster import *
REQUIRED_ACCEPTANCE_VISUAL_METRICS = (
    (
        ROOT / "target/acceptance/text-regression-crops/reference-comparison/sample-top-reference.png",
        300,
        0.75,
        0.98,
        0.10,
        0.35,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/reference-comparison/sample-top-candidate.png",
        300,
        0.75,
        0.98,
        0.10,
        0.35,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/reference-comparison/sample-top-diff.png",
        60,
        0.02,
        0.35,
        0.01,
        0.20,
    ),
    (
        ROOT
        / "target/acceptance/text-regression-crops/reference-comparison/sample-diagrams-reference.png",
        120,
        0.05,
        0.35,
        0.01,
        0.15,
    ),
    (
        ROOT
        / "target/acceptance/text-regression-crops/reference-comparison/sample-diagrams-candidate.png",
        120,
        0.05,
        0.35,
        0.01,
        0.15,
    ),
    (
        ROOT
        / "target/acceptance/text-regression-crops/reference-comparison/sample-diagrams-diff.png",
        60,
        0.02,
        0.35,
        0.01,
        0.20,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/diagram-control-icons.png",
        30,
        0.04,
        0.35,
        0.03,
        0.25,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/table-section.png",
        300,
        0.05,
        0.35,
        0.01,
        0.15,
    ),
)
REQUIRED_ACCEPTANCE_REFERENCE_PAIR_DIFF_METRICS = (
    (
        ROOT / "target/acceptance/text-regression-crops/reference-comparison/sample-top-reference.png",
        ROOT / "target/acceptance/text-regression-crops/reference-comparison/sample-top-candidate.png",
        "sample top text/link reference pair",
        0.035,
        0.130,
        0.160,
    ),
    (
        ROOT
        / "target/acceptance/text-regression-crops/reference-comparison/sample-diagrams-reference.png",
        ROOT
        / "target/acceptance/text-regression-crops/reference-comparison/sample-diagrams-candidate.png",
        "sample diagrams SVG reference pair",
        0.015,
        0.080,
        0.100,
    ),
)
REQUIRED_ACCEPTANCE_REFERENCE_TEXT_CONTRAST_METRICS = (
    (
        ROOT / "target/acceptance/text-regression-crops/reference-comparison/sample-top-reference.png",
        ROOT / "target/acceptance/text-regression-crops/reference-comparison/sample-top-candidate.png",
        "sample top text/link dark text contrast",
        0.45,
        18_000,
        17_000,
        0.93,
    ),
)
REQUIRED_ACCEPTANCE_CROP_CONTENT_METRICS = (
    (
        ROOT / "target/acceptance/text-regression-crops/title-body.png",
        300,
        2500,
        0,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/language-link.png",
        80,
        300,
        100,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/html-margin-center.png",
        80,
        5000,
        0,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/direct-html-margin-left.png",
        150,
        1500,
        0,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/hover-highlight.png",
        300,
        2500,
        0,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/wide-title-link-html.png",
        300,
        7500,
        100,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/table-section.png",
        300,
        5000,
        0,
    ),
)
