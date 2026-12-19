"""Centered HTML text regression cases."""
from __future__ import annotations

def html_center_selftest_failures(api: dict[str, object]) -> list[str]:
    failures: list[str] = []
    html_center_errors = api["acceptance_artifact_html_center_text_errors_from_values"](
        {
            "target/acceptance/text-regression-crops/html-margin-center.png:centered HTML heading": (
                311,
                477,
                174,
                193,
                833,
            ),
            "target/acceptance/text-regression-crops/html-margin-center.png:centered HTML paragraph": (
                111,
                669,
                313,
                326,
                1776,
            ),
        },
        {
            "target/acceptance/text-regression-crops/html-margin-center.png:centered HTML heading": (
                380,
                410,
                150,
                190,
                700,
                1_050,
            ),
            "target/acceptance/text-regression-crops/html-margin-center.png:centered HTML paragraph": (
                375,
                435,
                520,
                590,
                1_500,
                2_100,
            ),
        },
    )
    if html_center_errors:
        failures.append("acceptance html center scanner must accept centered text")
    html_center_errors = api["acceptance_artifact_html_center_text_errors_from_values"](
        {
            "target/acceptance/text-regression-crops/html-margin-center.png:centered HTML heading": (
                31,
                197,
                174,
                193,
                833,
            ),
            "target/acceptance/text-regression-crops/html-margin-center.png:centered HTML paragraph": (
                31,
                589,
                313,
                326,
                1776,
            ),
        },
        {
            "target/acceptance/text-regression-crops/html-margin-center.png:centered HTML heading": (
                380,
                410,
                150,
                190,
                700,
                1_050,
            ),
            "target/acceptance/text-regression-crops/html-margin-center.png:centered HTML paragraph": (
                375,
                435,
                520,
                590,
                1_500,
                2_100,
            ),
        },
    )
    if not any("wrong centered text position" in error for error in html_center_errors):
        failures.append("acceptance html center scanner must reject left-aligned HTML")
    return failures
