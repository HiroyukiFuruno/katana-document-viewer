"""Storybook acceptance DoD configuration."""
from __future__ import annotations

try:
    from scripts.release.justfile_source import effective_justfile_sources
except ModuleNotFoundError:
    from justfile_source import effective_justfile_sources

try:
    from scripts.release.dod_config_core import *
    from scripts.release.dod_config_acceptance import *
except ModuleNotFoundError:
    from dod_config_core import *
    from dod_config_acceptance import *
REQUIRED_ACCEPTANCE_ARTIFACT_PATHS = (
    ROOT / "target/acceptance/kdv-storybook-acceptance-contact-sheet.png",
    ROOT / "target/acceptance/kdv-storybook-text-regression-crops.png",
    ROOT / "target/acceptance/kdv-storybook-katana-reference-comparison.png",
    ROOT / "target/acceptance/text-regression-crops/title-body.png",
    ROOT / "target/acceptance/text-regression-crops/language-link.png",
    ROOT / "target/acceptance/text-regression-crops/html-margin-center.png",
    ROOT / "target/acceptance/text-regression-crops/direct-html-margin-left.png",
    ROOT / "target/acceptance/text-regression-crops/hover-highlight.png",
    ROOT / "target/acceptance/text-regression-crops/wide-title-link-html.png",
    ROOT / "target/acceptance/text-regression-crops/diagram-control-icons.png",
    ROOT / "target/acceptance/text-regression-crops/table-section.png",
    ROOT / "target/acceptance/kdv-storybook-scroll-performance.txt",
    ROOT / "target/acceptance/text-regression-crops/reference-comparison/sample-top-reference.png",
    ROOT / "target/acceptance/text-regression-crops/reference-comparison/sample-top-candidate.png",
    ROOT / "target/acceptance/text-regression-crops/reference-comparison/sample-top-diff.png",
    ROOT
    / "target/acceptance/text-regression-crops/reference-comparison/sample-diagrams-reference.png",
    ROOT
    / "target/acceptance/text-regression-crops/reference-comparison/sample-diagrams-candidate.png",
    ROOT
    / "target/acceptance/text-regression-crops/reference-comparison/sample-diagrams-diff.png",
    ROOT / "target/acceptance/preview-crop-reference/katana_sample_md-preview-crop_reference.ppm",
    ROOT / "target/acceptance/preview-crop-reference/katana_sample_md-preview-crop_preview.ppm",
    ROOT
    / "target/acceptance/preview-crop-reference/katana_sample_diagrams_md-preview-crop_reference.ppm",
    ROOT
    / "target/acceptance/preview-crop-reference/katana_sample_diagrams_md-preview-crop_preview.ppm",
    ROOT / "target/acceptance/kdv-storybook-acceptance-artifacts.sha256",
    ROOT / "target/acceptance/kdv-storybook-live-acceptance-artifacts.sha256",
    ROOT / "target/acceptance/kdv-storybook-live-acceptance.log",
)
REQUIRED_LIVE_ACCEPTANCE_ARTIFACT_PATHS = (
    ROOT / "target/acceptance/kdv-storybook-live-interactive.png",
    ROOT / "target/acceptance/kdv-storybook-live-light-toggle.png",
)
REQUIRED_ACCEPTANCE_SOURCE_ARTIFACT_PATHS = (
    ROOT / "target/kdv-storybook-window-hover-smoke.png",
    ROOT / "target/kdv-storybook-window-sidebar-smoke.png",
    ROOT / "target/kdv-storybook-window-sidebar-smoke-file-hover.png",
    ROOT / "target/kdv-storybook-window-sidebar-smoke-file-click.png",
    ROOT / "target/kdv-storybook-window-sidebar-smoke-settings-hover.png",
    ROOT / "target/kdv-storybook-window-sidebar-smoke-settings-click.png",
    ROOT / "target/kdv-storybook-window-sidebar-narrow-smoke.png",
    ROOT / "target/kdv-storybook-window-sidebar-narrow-smoke-file-hover.png",
    ROOT / "target/kdv-storybook-window-sidebar-narrow-smoke-file-click.png",
    ROOT / "target/kdv-storybook-window-sidebar-narrow-smoke-settings-hover.png",
    ROOT / "target/kdv-storybook-window-sidebar-narrow-smoke-settings-click.png",
    ROOT / "target/kdv-storybook-window-sidebar-large-smoke.png",
    ROOT / "target/kdv-storybook-window-sidebar-large-smoke-file-hover.png",
    ROOT / "target/kdv-storybook-window-sidebar-large-smoke-file-click.png",
    ROOT / "target/kdv-storybook-window-sidebar-large-smoke-settings-hover.png",
    ROOT / "target/kdv-storybook-window-sidebar-large-smoke-settings-click.png",
    ROOT / "target/kdv-storybook-window-html-margin-smoke.png",
    ROOT / "target/kdv-storybook-window-hover-wide-smoke.png",
    ROOT / "target/kdv-storybook-window-diagram-smoke.png",
    ROOT / "target/kdv-storybook-window-diagram-smoke-hover-zoom-in.png",
    ROOT / "target/kdv-storybook-window-diagram-smoke-zoom-in.png",
    ROOT / "target/kdv-storybook-window-diagram-smoke-hover-pan-right.png",
    ROOT / "target/kdv-storybook-window-diagram-smoke-pan-right.png",
    ROOT / "target/kdv-storybook-window-diagram-smoke-hover-pan-down.png",
    ROOT / "target/kdv-storybook-window-diagram-smoke-pan-down.png",
    ROOT / "target/kdv-storybook-window-diagram-smoke-hover-reset-view.png",
    ROOT / "target/kdv-storybook-window-diagram-hidpi-smoke-hover-reset-view.png",
    ROOT / "target/kdv-storybook-window-diagram-smoke-reset-view.png",
    ROOT / "target/kdv-storybook-window-diagram-smoke-hover-pan-left.png",
    ROOT / "target/kdv-storybook-window-diagram-smoke-pan-left.png",
    ROOT / "target/kdv-storybook-window-diagram-smoke-hover-pan-up.png",
    ROOT / "target/kdv-storybook-window-diagram-smoke-pan-up.png",
    ROOT / "target/kdv-storybook-window-diagram-smoke-hover-zoom-out.png",
    ROOT / "target/kdv-storybook-window-diagram-smoke-zoom-out.png",
    ROOT / "target/kdv-storybook-window-diagram-smoke-hover-trackpad-help.png",
    ROOT / "target/kdv-storybook-window-diagram-smoke-trackpad-help.png",
    ROOT / "target/kdv-storybook-window-diagram-smoke-hover-fullscreen.png",
    ROOT / "target/kdv-storybook-window-diagram-smoke-fullscreen.png",
    ROOT / "target/kdv-storybook-window-drawio-diagram-smoke.png",
    ROOT / "target/kdv-storybook-window-drawio-diagram-smoke-hover-zoom-in.png",
    ROOT / "target/kdv-storybook-window-drawio-diagram-smoke-zoom-in.png",
    ROOT / "target/kdv-storybook-window-drawio-diagram-smoke-hover-pan-right.png",
    ROOT / "target/kdv-storybook-window-drawio-diagram-smoke-pan-right.png",
    ROOT / "target/kdv-storybook-window-drawio-diagram-smoke-hover-pan-down.png",
    ROOT / "target/kdv-storybook-window-drawio-diagram-smoke-pan-down.png",
    ROOT / "target/kdv-storybook-window-drawio-diagram-smoke-hover-reset-view.png",
    ROOT / "target/kdv-storybook-window-drawio-diagram-smoke-reset-view.png",
    ROOT / "target/kdv-storybook-window-drawio-diagram-smoke-hover-pan-left.png",
    ROOT / "target/kdv-storybook-window-drawio-diagram-smoke-pan-left.png",
    ROOT / "target/kdv-storybook-window-drawio-diagram-smoke-hover-pan-up.png",
    ROOT / "target/kdv-storybook-window-drawio-diagram-smoke-pan-up.png",
    ROOT / "target/kdv-storybook-window-drawio-diagram-smoke-hover-zoom-out.png",
    ROOT / "target/kdv-storybook-window-drawio-diagram-smoke-zoom-out.png",
    ROOT / "target/kdv-storybook-window-drawio-diagram-smoke-hover-trackpad-help.png",
    ROOT / "target/kdv-storybook-window-drawio-diagram-smoke-trackpad-help.png",
    ROOT / "target/kdv-storybook-window-drawio-diagram-smoke-hover-fullscreen.png",
    ROOT / "target/kdv-storybook-window-drawio-diagram-smoke-fullscreen.png",
    ROOT / "target/kdv-storybook-window-footnote-smoke.png",
    ROOT / "target/kdv-storybook-window-footnote-smoke-reference.png",
    ROOT / "target/kdv-storybook-window-footnote-smoke-definition.png",
    ROOT / "target/kdv-storybook-window-table-smoke.png",
    ROOT / "target/kdv-storybook-window-code-copy-smoke.png",
    ROOT / "target/kdv-storybook-window-code-copy-smoke-hover.png",
    ROOT / "target/kdv-storybook-window-code-copy-smoke-copied.png",
    ROOT / "target/kdv-storybook-window-selection-smoke.png",
    ROOT / "target/kdv-storybook-window-slideshow-smoke.png",
    ROOT / "target/kdv-storybook-window-slideshow-smoke-mode.png",
    ROOT / "target/kdv-storybook-window-slideshow-smoke-next.png",
    ROOT / "target/kdv-storybook-window-slideshow-smoke-previous.png",
    ROOT / "target/kdv-storybook-window-slideshow-smoke-close.png",
)
REQUIRED_ACCEPTANCE_SOURCE_CODE_PATHS = (
    ROOT / "Cargo.toml",
    ROOT / "Cargo.lock",
    *effective_justfile_sources(ROOT / "Justfile"),
    ROOT / "scripts/release/justfile_source.py",
    ROOT / "scripts/release/assert-viewer-recovery-dod.py",
    *DOD_CONFIGURATION_SOURCES,
    *DOD_SUPPORT_MODULE_SOURCES,
    ROOT / "scripts/release/generate-storybook-acceptance-artifact.sh",
    ROOT / "scripts/release/generate-storybook-live-acceptance-artifact.sh",
    ROOT
    / "crates/katana-document-viewer/src/preview_runtime/storybook_score_gate_tests.rs",
    ROOT / "crates/katana-document-viewer/src/viewer/image_surface.rs",
    ROOT / "crates/katana-document-viewer/src/viewer/image_surface_factory.rs",
    ROOT / "crates/katana-document-viewer/src/viewer/image_surface_tests.rs",
    ROOT
    / "crates/katana-document-viewer/src/viewer/node_plan/builder_surface_height_test_support.rs",
    ROOT
    / "crates/katana-document-viewer/src/viewer/node_plan/builder_surface_height_tests.rs",
    ROOT / "crates/katana-document-viewer/src/viewer/node_plan/builder_media_height.rs",
    ROOT / "crates/katana-document-viewer/src/viewer/node_plan/builder_media_asset_height.rs",
    ROOT / "tools/kdv-storybook/src/args.rs",
    ROOT / "tools/kdv-storybook/src/main.rs",
    ROOT / "tools/kdv-storybook/src/frame_score_preview_crop_tests.rs",
    ROOT / "tools/kdv-storybook/src/frame_score_visual_tests.rs",
    ROOT / "tools/kdv-storybook/src/frame_surface_parity_tests.rs",
    ROOT / "tools/kdv-storybook/src/frame_performance_tests.rs",
    ROOT / "tools/kdv-storybook/src/preview_build_methods.rs",
    ROOT / "tools/kdv-storybook/src/window_command/tests/diagram.rs",
    ROOT / "tools/kdv-storybook/src/window/scroll_lazy_scene_tests.rs",
    ROOT / "tools/kdv-storybook/src/window_asset_job.rs",
    ROOT / "tools/kdv-storybook/src/window_asset_job_tests.rs",
    ROOT / "tools/kdv-storybook/src/window_loop.rs",
    ROOT / "tools/kdv-storybook/src/window_loop_tests.rs",
    ROOT / "tools/kdv-storybook/src/window_mouse.rs",
    ROOT / "tools/kdv-storybook/src/preview_theme_bridge.rs",
    ROOT / "tools/kdv-storybook/src/window_tests.rs",
    ROOT / "tools/kdv-storybook/src/document_viewer.rs",
    ROOT / "tools/kdv-storybook/src/test_assert.rs",
    ROOT / "tools/kdv-storybook/src/document_viewer/media_control_icons.rs",
    ROOT / "tools/kdv-storybook/src/document_viewer/node_factory_media_controls.rs",
    ROOT / "tools/kdv-storybook/src/document_viewer/node_factory_media_display_tests.rs",
    ROOT / "tools/kdv-storybook/src/document_viewer/node_factory.rs",
    ROOT / "tools/kdv-storybook/src/document_viewer/node_factory_media_geometry.rs",
    ROOT / "tools/kdv-storybook/src/document_viewer/node_factory_media_impl.rs",
    ROOT / "tools/kdv-storybook/src/document_viewer/node_factory_media_impl_tests.rs",
    ROOT / "tools/kdv-storybook/src/document_viewer/node_factory_media_fixture.rs",
    ROOT / "tools/kdv-storybook/src/document_viewer/node_factory_media_frame_tests.rs",
    ROOT / "tools/kdv-storybook/src/document_viewer/node_factory_media_frame_row_tests.rs",
    ROOT / "tools/kdv-storybook/src/document_viewer/node_factory_media_control_tests.rs",
    ROOT / "tools/kdv-storybook/src/document_viewer/config_tests.rs",
)
REQUIRED_ACCEPTANCE_SOURCE_CODE_ROOTS = (
    ROOT / "crates/katana-document-viewer/src",
    ROOT / "crates/katana-document-viewer/tests",
    ROOT / "crates/kdv-linter/src",
    ROOT / "tools/kdv-storybook/src",
)
REQUIRED_ACCEPTANCE_REFERENCE_ARTIFACT_SOURCE_PATHS = (
    ROOT / "assets/reference/katana/preview_crops/sample-top.png",
    ROOT / "assets/reference/katana/preview_crops/sample-diagrams-top.png",
)
REQUIRED_ACCEPTANCE_SOURCE_PNG_MIN_DIMENSION = 100
REQUIRED_ACCEPTANCE_SOURCE_PNG_ARTIFACTS = tuple(
    (
        path,
        REQUIRED_ACCEPTANCE_SOURCE_PNG_MIN_DIMENSION,
        REQUIRED_ACCEPTANCE_SOURCE_PNG_MIN_DIMENSION,
    )
    for path in REQUIRED_ACCEPTANCE_SOURCE_ARTIFACT_PATHS
)
