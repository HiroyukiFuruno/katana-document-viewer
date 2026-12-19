"""Content checks for cropped acceptance raster artifacts."""
from __future__ import annotations

import pathlib

try:
    from scripts.release.dod_artifact_content_validators import *
    from scripts.release.dod_artifact_raster import magick_binary
    from scripts.release.dod_config_metrics import *
    from scripts.release.dod_config_raster import *
    from scripts.release.dod_diagram_control_metrics import *
    from scripts.release.dod_html_center_metrics import *
    from scripts.release.dod_hover_highlight_metrics import *
    from scripts.release.dod_image_metrics import *
    from scripts.release.dod_link_underline_metrics import *
    from scripts.release.dod_live_interaction_metrics import *
    from scripts.release.dod_live_light_metrics import *
    from scripts.release.dod_margin_metrics import *
    from scripts.release.dod_reference_content_metrics import *
    from scripts.release.dod_reference_pair_metrics import *
    from scripts.release.dod_reference_text_metrics import *
    from scripts.release.dod_sidebar_metrics import *
    from scripts.release.dod_table_grid_metrics import *
    from scripts.release.dod_table_section_metrics import *
    from scripts.release.dod_text_band_metrics import *
except ModuleNotFoundError:
    from dod_artifact_content_validators import *
    from dod_artifact_raster import magick_binary
    from dod_config_metrics import *
    from dod_config_raster import *
    from dod_diagram_control_metrics import *
    from dod_html_center_metrics import *
    from dod_hover_highlight_metrics import *
    from dod_image_metrics import *
    from dod_link_underline_metrics import *
    from dod_live_interaction_metrics import *
    from dod_live_light_metrics import *
    from dod_margin_metrics import *
    from dod_reference_content_metrics import *
    from dod_reference_pair_metrics import *
    from dod_reference_text_metrics import *
    from dod_sidebar_metrics import *
    from dod_table_grid_metrics import *
    from dod_table_section_metrics import *
    from dod_text_band_metrics import *


def acceptance_artifact_crop_content_errors() -> list[str]:
    magick = magick_binary()
    if magick is None:
        return ["acceptance artifact crop content check requires ImageMagick `magick`."]
    observed = {
        str(path.relative_to(ROOT)): acceptance_artifact_crop_content_values(magick, path)
        for path, *_ in REQUIRED_ACCEPTANCE_CROP_CONTENT_METRICS
        if path.is_file() and path.stat().st_size > 0
    }
    thresholds = {
        str(path.relative_to(ROOT)): (min_colors, min_bright, min_blue)
        for path, min_colors, min_bright, min_blue in REQUIRED_ACCEPTANCE_CROP_CONTENT_METRICS
    }
    changed_observed = {
        (str(before.relative_to(ROOT)), str(after.relative_to(ROOT))):
        acceptance_artifact_changed_pixels(magick, before, after)
        for before, after, _ in REQUIRED_ACCEPTANCE_CROP_CHANGED_PIXELS
        if before.is_file() and before.stat().st_size > 0 and after.is_file() and after.stat().st_size > 0
    }
    changed_thresholds = {
        (str(before.relative_to(ROOT)), str(after.relative_to(ROOT))): minimum
        for before, after, minimum in REQUIRED_ACCEPTANCE_CROP_CHANGED_PIXELS
    }
    return (
        acceptance_artifact_crop_content_errors_from_values(observed, thresholds)
        + acceptance_artifact_changed_pixels_errors_from_values(changed_observed, changed_thresholds)
        + acceptance_artifact_reference_pair_diff_errors(magick)
        + acceptance_artifact_reference_text_contrast_errors(magick)
        + acceptance_artifact_reference_content_errors(magick)
        + acceptance_artifact_reference_edge_ratio_errors(magick)
        + acceptance_artifact_live_window_size_errors(magick)
        + acceptance_artifact_live_interactive_content_errors(magick)
        + acceptance_artifact_live_light_text_errors(magick)
        + acceptance_artifact_title_body_text_errors(magick)
        + acceptance_artifact_direct_margin_left_errors(
            magick, ROOT / "target/acceptance/text-regression-crops/direct-html-margin-left.png"
        )
        + acceptance_artifact_table_section_errors(
            magick, ROOT / "target/acceptance/text-regression-crops/table-section.png"
        )
        + acceptance_artifact_table_grid_errors(magick)
        + acceptance_artifact_diagram_control_icon_grid_errors(
            magick, ROOT / "target/acceptance/text-regression-crops/diagram-control-icons.png"
        )
        + acceptance_artifact_diagram_control_strip_errors(magick)
        + acceptance_artifact_html_center_text_errors(magick)
        + acceptance_artifact_link_underline_errors(magick)
        + acceptance_artifact_hover_highlight_errors(magick)
        + acceptance_artifact_sidebar_selected_row_errors(magick)
    )


def acceptance_artifact_crop_content_values(
    magick: str, path: pathlib.Path
) -> tuple[int, float, float]:
    colors = magick_float(magick, [str(path), "-format", "%k", "info:"])
    bright_pixels = magick_float(
        magick,
        [str(path), "-alpha", "off", "-colorspace", "Gray", "-threshold", "35%",
         "-format", "%[fx:mean*w*h]", "info:"],
    )
    blue_pixels = magick_float(
        magick,
        [str(path), "-alpha", "off", "-fx", "(b > r + 0.08 && b > g + 0.02 && b > 0.35) ? 1 : 0",
         "-format", "%[fx:mean*w*h]", "info:"],
    )
    return (int(colors), bright_pixels, blue_pixels)
