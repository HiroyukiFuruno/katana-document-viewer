"""Title/body text-band regression cases."""
from __future__ import annotations

try:
    from scripts.release.dod_config_geometry_a import *
except ModuleNotFoundError:
    from dod_config_geometry_a import *

def text_band_selftest_failures(api: dict[str, object]) -> list[str]:
    failures: list[str] = []
    title_body_thresholds = {
        f"{path.relative_to(ROOT)}:{name}": (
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
            name,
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
        ) in REQUIRED_ACCEPTANCE_TITLE_BODY_TEXT_BANDS
    }
    title_body_errors = api["acceptance_artifact_title_body_text_errors_from_values"](
        {
            "target/acceptance/text-regression-crops/title-body.png:title heading": (
                17,
                407,
                42,
                64,
                2_788,
            ),
            "target/acceptance/text-regression-crops/title-body.png:body first line": (
                16,
                730,
                93,
                106,
                2_108,
            ),
            "target/acceptance/text-regression-crops/title-body.png:body second line": (
                17,
                525,
                114,
                127,
                1_583,
            ),
        },
        title_body_thresholds,
    )
    if title_body_errors:
        failures.append("acceptance title/body scanner must accept expected text bands")
    second_line_label = "target/acceptance/text-regression-crops/title-body.png:body second line"
    second_line_thresholds = {second_line_label: title_body_thresholds[second_line_label]}
    if api["acceptance_artifact_title_body_text_errors_from_values"](
        {second_line_label: (17, 502, 114, 127, 1_765)}, second_line_thresholds
    ):
        failures.append("acceptance second line must accept the independent reference area")
    if not any("wrong title/body text area" in error for error in
               api["acceptance_artifact_title_body_text_errors_from_values"](
                   {second_line_label: (17, 525, 114, 127, 1_549)}, second_line_thresholds
               )):
        failures.append("acceptance second line must reject insufficient text area")
    title_body_errors = api["acceptance_artifact_title_body_text_errors_from_values"](
        {
            "target/acceptance/text-regression-crops/title-body.png:title heading": (
                17,
                407,
                42,
                57,
                2_788,
            ),
            "target/acceptance/text-regression-crops/title-body.png:body first line": (
                16,
                730,
                93,
                106,
                2_108,
            ),
            "target/acceptance/text-regression-crops/title-body.png:body second line": (
                17,
                525,
                114,
                127,
                1_583,
            ),
        },
        title_body_thresholds,
    )
    if not any("wrong title/body text height" in error for error in title_body_errors):
        failures.append("acceptance title/body scanner must reject crushed title text")
    title_body_errors = api["acceptance_artifact_title_body_text_errors_from_values"](
        {
            "target/acceptance/text-regression-crops/title-body.png:title heading": (
                17,
                407,
                42,
                64,
                2_788,
            ),
            "target/acceptance/text-regression-crops/title-body.png:body first line": (
                16,
                520,
                93,
                106,
                1_700,
            ),
            "target/acceptance/text-regression-crops/title-body.png:body second line": (
                17,
                525,
                114,
                127,
                1_583,
            ),
        },
        title_body_thresholds,
    )
    if not any("wrong title/body text width" in error for error in title_body_errors):
        failures.append("acceptance title/body scanner must reject clipped body text")
    return failures
