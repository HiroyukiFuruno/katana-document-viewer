"""Reference-content, live artifact, log, and scroll regression cases."""
from __future__ import annotations

def reference_live_selftest_failures(api: dict[str, object]) -> list[str]:
    failures: list[str] = []
    reference_content_errors = api["acceptance_artifact_reference_content_errors_from_values"](
        {
            "target/acceptance/text-regression-crops/reference-comparison/sample-top-reference.png": (
                40.0,
                10_000.0,
            ),
            "target/acceptance/text-regression-crops/reference-comparison/sample-diagrams-reference.png": (
                0.0,
                250.0,
            ),
        },
        {
            "target/acceptance/text-regression-crops/reference-comparison/sample-top-reference.png": (
                100.0,
                0.0,
            ),
            "target/acceptance/text-regression-crops/reference-comparison/sample-diagrams-reference.png": (
                0.0,
                1000.0,
            ),
        },
    )
    if not any("reference crop" in error and "link-blue" in error for error in reference_content_errors):
        failures.append(
            "acceptance reference content scanner must reject missing link-blue pixels"
        )
    if not any("SVG/diagram edge pixels" in error for error in reference_content_errors):
        failures.append(
            "acceptance reference content scanner must reject missing diagram edges"
        )
    edge_ratio_errors = api["acceptance_artifact_reference_edge_ratio_errors_from_values"](
        {"sample diagrams full-resolution SVG edge ratio": (10_000.0, 9_000.0)},
        {"sample diagrams full-resolution SVG edge ratio": 0.95},
    )
    if not any("edge ratio too low" in error for error in edge_ratio_errors):
        failures.append(
            "acceptance reference edge ratio scanner must reject blurry diagram candidate"
        )
    live_theme_errors = api["acceptance_artifact_live_theme_errors_from_values"](
        (10.0, 5.0, 3.0),
        (100_000.0, 100_000.0, 50_000.0),
        "target/acceptance/kdv-storybook-live-interactive.png -> "
        "target/acceptance/kdv-storybook-live-light-toggle.png",
    )
    if not any("did not switch to light theme" in error for error in live_theme_errors):
        failures.append("acceptance live theme scanner must reject inert light toggle")
    live_window_size_errors = api["acceptance_artifact_live_window_size_errors_from_values"](
        {
            "target/acceptance/kdv-storybook-live-light-toggle.png": (4032, 2624),
        },
        {
            "target/acceptance/kdv-storybook-live-light-toggle.png": (2560, 1864),
        },
    )
    if not any("expected headless canvas size" in error for error in live_window_size_errors):
        failures.append(
            "acceptance live canvas size scanner must reject unexpected dimensions"
        )
    live_interactive_content_errors = (
        api["acceptance_artifact_live_interactive_content_errors_from_values"](
            (0.0, 72.0),
            (20_000.0, 128.0),
            "target/acceptance/kdv-storybook-live-interactive.png:"
            "live interactive initial content",
        )
    )
    if not any(
        "bright content pixels" in error for error in live_interactive_content_errors
    ):
        failures.append(
            "acceptance live interactive content scanner must reject blank captures"
        )
    live_light_text_errors = api["acceptance_artifact_live_light_text_errors_from_values"](
        (1_800_000.0, 5_000.0, 0.95),
        (1_500_000.0, 20_000.0, 0.90),
        "target/acceptance/kdv-storybook-live-light-toggle.png:live light viewer content",
    )
    if not any("dark text pixels" in error for error in live_light_text_errors):
        failures.append(
            "acceptance live light text scanner must reject low-contrast light text"
        )
    live_light_background_errors = api["acceptance_artifact_live_light_text_errors_from_values"](
        (10_000.0, 30_000.0, 0.60),
        (1_500_000.0, 20_000.0, 0.90),
        "target/acceptance/kdv-storybook-live-light-toggle.png:live light viewer content",
    )
    if not any(
        "bright background pixels" in error for error in live_light_background_errors
    ):
        failures.append(
            "acceptance live light text scanner must reject dark-theme viewer background"
        )
    log_errors = api["acceptance_artifact_log_errors_from_text"](
        "target/acceptance/kdv-storybook-live-acceptance.log",
        "\n".join(
            [
                "storybook live acceptance headless artifact ready width=1280 height=932 scale=2.0",
                "storybook live acceptance interactive content ready source=headless",
                "storybook live acceptance clicked dark toggle at x=1 y=2",
                "storybook live acceptance theme switch verified: changed_pixels=1",
                "[kdv-storybook] asset job result send failed: sending on a closed channel",
            ]
        ),
    )
    if not any("asset job result send failed" in error for error in log_errors):
        failures.append("acceptance log scanner must reject closed channel noise")
    empty_log_errors = api["acceptance_artifact_log_errors_from_text"](
        "target/acceptance/kdv-storybook-live-acceptance.log",
        "",
    )
    if not any("missing required marker" in error for error in empty_log_errors):
        failures.append("acceptance log scanner must reject empty live logs")
    scroll_performance_errors = api["acceptance_artifact_scroll_performance_errors_from_text"](
        "target/acceptance/kdv-storybook-scroll-performance.txt",
        "\n".join(
            [
                "scenario=large_loaded_diagram_wheel_present",
                "fixture=katana/sample_drawio_performance.md",
                "frame_count=8",
                "budget_ms=130.000",
                "elapsed_ms=140.000",
                "full_preview_redraw_fallback_count=1",
            ]
        ),
    )
    if not any("full preview redraw fallback" in error for error in scroll_performance_errors):
        failures.append(
            "acceptance scroll performance scanner must reject full redraw fallback"
        )
    if not any("exceeded budget" in error for error in scroll_performance_errors):
        failures.append("acceptance scroll performance scanner must reject slow frames")
    crop_changed_errors = api["acceptance_artifact_changed_pixels_errors_from_values"](
        {
            (
                "target/acceptance/text-regression-crops/title-body.png",
                "target/acceptance/text-regression-crops/hover-highlight.png",
            ): 12.0
        },
        {
            (
                "target/acceptance/text-regression-crops/title-body.png",
                "target/acceptance/text-regression-crops/hover-highlight.png",
            ): 250.0
        },
    )
    if not any("changed pixels" in error for error in crop_changed_errors):
        failures.append("acceptance crop change scanner must reject inert hover crop")
    return failures
