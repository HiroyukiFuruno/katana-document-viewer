"""Storybook acceptance DoD configuration."""
from __future__ import annotations
try:
    from scripts.release.dod_config_core import *
except ModuleNotFoundError:
    from dod_config_core import *
REQUIRED_ACCEPTANCE_CHECKS = (
    "just storybook",
    "Markdown 本文",
    "SVG / Mermaid / Draw.io / math",
    "図形 controls",
    "footnote jump / backlink",
    "slideshow mode",
    "左 sidebar FileTree / SettingsList",
    "縦 scroll",
    "KatanA viewer / export HTML / export PDF",
)
REQUIRED_MATRIX_HEADING = "## Automated Evidence Matrix"
REQUIRED_ACCEPTANCE_ARTIFACTS = (
    "just storybook-release-acceptance-artifacts",
    "just storybook-acceptance-artifact",
    "just storybook-live-acceptance-artifact",
    "target/acceptance/kdv-storybook-acceptance-contact-sheet.png",
    "target/acceptance/kdv-storybook-text-regression-crops.png",
    "target/acceptance/kdv-storybook-katana-reference-comparison.png",
    "target/acceptance/text-regression-crops/table-section.png",
    "target/acceptance/kdv-storybook-scroll-performance.txt",
    "target/kdv-storybook-window-code-copy-smoke-copied.png",
    "target/acceptance/kdv-storybook-acceptance-artifacts.sha256",
    "target/acceptance/kdv-storybook-live-interactive.png",
    "target/acceptance/kdv-storybook-live-light-toggle.png",
    "target/acceptance/kdv-storybook-live-acceptance.log",
    "target/acceptance/kdv-storybook-live-acceptance-artifacts.sha256",
)
REQUIRED_ACCEPTANCE_MATRIX_EVIDENCE_TOKENS = (
    (
        "just storybook",
        (
            "target/release/kdv-storybook --interactive --frames 0",
            "storybook-entrypoint-check",
        ),
    ),
    (
        "Markdown 本文",
        (
            "storybook-content-check-core",
            "KatanA reference artifact",
            "direct_html_margin_left_fixture_reaches_frame_pixels",
        ),
    ),
    (
        "SVG / Mermaid / Draw.io / math",
        (
            "storybook-diagram-load-check-core",
            "KDV SVG metrics",
            "storybook-scroll-resize-contract-check",
        ),
    ),
    (
        "図形 controls",
        (
            "storybook-media-control-clickability-check-full-core",
            "diagram_controls_use_katana_icon_preset_by_default",
            "fullscreen",
        ),
    ),
    (
        "footnote jump / backlink",
        (
            "storybook-link-footnote-check-core",
            "storybook-code-block-check-core",
            "kdv-storybook-window-code-copy-smoke-copied.png",
        ),
    ),
    (
        "slideshow mode",
        (
            "storybook-slideshow-check-core",
            "storybook-window-slideshow-screenshot-smoke",
        ),
    ),
    (
        "左 sidebar FileTree / SettingsList",
        (
            "storybook-treeview-check-core",
            "storybook-settings-contract-check-core",
            "storybook-window-sidebar-screenshot-smoke",
        ),
    ),
    (
        "縦 scroll",
        (
            "storybook-scroll-resize-contract-check",
            "storybook-performance-check-core",
            "full_preview_redraw_fallback_count=0",
        ),
    ),
    (
        "KatanA viewer / export HTML / export PDF",
        (
            "storybook-score-check",
            "export HTML",
            "export PDF",
            "score",
        ),
    ),
)
