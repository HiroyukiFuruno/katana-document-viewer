"""Storybook acceptance DoD configuration."""
from __future__ import annotations
try:
    from scripts.release.dod_config_core import *
    from scripts.release.dod_config_paths import *
except ModuleNotFoundError:
    from dod_config_core import *
    from dod_config_paths import *
REQUIRED_ACCEPTANCE_PNG_ARTIFACTS = (
    (
        ROOT / "target/acceptance/kdv-storybook-acceptance-contact-sheet.png",
        900,
        1200,
    ),
    (
        ROOT / "target/acceptance/kdv-storybook-text-regression-crops.png",
        700,
        900,
    ),
    (
        ROOT / "target/acceptance/kdv-storybook-katana-reference-comparison.png",
        2000,
        900,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/diagram-control-icons.png",
        100,
        140,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/title-body.png",
        740,
        180,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/language-link.png",
        640,
        100,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/html-margin-center.png",
        720,
        390,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/direct-html-margin-left.png",
        740,
        260,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/hover-highlight.png",
        740,
        180,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/wide-title-link-html.png",
        1480,
        460,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/table-section.png",
        740,
        780,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/reference-comparison/sample-top-reference.png",
        700,
        300,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/reference-comparison/sample-top-candidate.png",
        700,
        300,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/reference-comparison/sample-top-diff.png",
        700,
        300,
    ),
    (
        ROOT
        / "target/acceptance/text-regression-crops/reference-comparison/sample-diagrams-reference.png",
        700,
        500,
    ),
    (
        ROOT
        / "target/acceptance/text-regression-crops/reference-comparison/sample-diagrams-candidate.png",
        700,
        500,
    ),
    (
        ROOT
        / "target/acceptance/text-regression-crops/reference-comparison/sample-diagrams-diff.png",
        700,
        500,
    ),
    (
        ROOT / "target/acceptance/kdv-storybook-live-interactive.png",
        1000,
        700,
    ),
    (
        ROOT / "target/acceptance/kdv-storybook-live-light-toggle.png",
        1000,
        700,
    ),
) + REQUIRED_ACCEPTANCE_SOURCE_PNG_ARTIFACTS
REQUIRED_ACCEPTANCE_PPM_ARTIFACTS = (
    (
        ROOT / "target/acceptance/preview-crop-reference/katana_sample_md-preview-crop_reference.ppm",
        1280,
        2400,
    ),
    (
        ROOT / "target/acceptance/preview-crop-reference/katana_sample_md-preview-crop_preview.ppm",
        1280,
        2400,
    ),
    (
        ROOT
        / "target/acceptance/preview-crop-reference/katana_sample_diagrams_md-preview-crop_reference.ppm",
        1280,
        2400,
    ),
    (
        ROOT
        / "target/acceptance/preview-crop-reference/katana_sample_diagrams_md-preview-crop_preview.ppm",
        1280,
        2400,
    ),
)
