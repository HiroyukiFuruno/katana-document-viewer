"""Link underline metric regression cases."""
from __future__ import annotations

try:
    from scripts.release.dod_config_geometry_b import *
except ModuleNotFoundError:
    from dod_config_geometry_b import *

def link_metric_selftest_failures(api: dict[str, object]) -> list[str]:
    failures: list[str] = []
    link_underline_errors = api["acceptance_artifact_link_underline_errors_from_values"](
        {
            "target/acceptance/text-regression-crops/language-link.png": (
                312,
                353,
                26,
                42,
                276,
                42,
            ),
            "target/acceptance/text-regression-crops/wide-title-link-html.png": (
                786,
                827,
                95,
                111,
                276,
                42,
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
                min_area,
                max_area,
                min_bottom_pixels,
            )
            for (
                path,
                min_x,
                max_x,
                min_y,
                max_y,
                min_width,
                max_width,
                min_area,
                max_area,
                min_bottom_pixels,
            ) in REQUIRED_ACCEPTANCE_LINK_UNDERLINE_BANDS
        },
    )
    if link_underline_errors:
        failures.append("acceptance link underline scanner must accept expected geometry")
    link_underline_errors = api["acceptance_artifact_link_underline_errors_from_values"](
        {
            "target/acceptance/text-regression-crops/language-link.png": (
                312,
                520,
                26,
                42,
                520,
                210,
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
                min_area,
                max_area,
                min_bottom_pixels,
            )
            for (
                path,
                min_x,
                max_x,
                min_y,
                max_y,
                min_width,
                max_width,
                min_area,
                max_area,
                min_bottom_pixels,
            ) in REQUIRED_ACCEPTANCE_LINK_UNDERLINE_BANDS
        },
    )
    if not any("wrong link underline width" in error for error in link_underline_errors):
        failures.append("acceptance link underline scanner must reject full-row underline")
    link_underline_errors = api["acceptance_artifact_link_underline_errors_from_values"](
        {
            "target/acceptance/text-regression-crops/language-link.png": (
                312,
                354,
                0,
                10,
                159,
                7,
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
                min_area,
                max_area,
                min_bottom_pixels,
            )
            for (
                path,
                min_x,
                max_x,
                min_y,
                max_y,
                min_width,
                max_width,
                min_area,
                max_area,
                min_bottom_pixels,
            ) in REQUIRED_ACCEPTANCE_LINK_UNDERLINE_BANDS
        },
    )
    if not any("too few underline pixels" in error for error in link_underline_errors):
        failures.append("acceptance link underline scanner must reject missing underline")
    return failures
