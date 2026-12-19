"""Margin and table-section geometry regression cases."""
from __future__ import annotations

try:
    from scripts.release.dod_geometry_bands import CropBand
except ModuleNotFoundError:
    from dod_geometry_bands import CropBand

def margin_table_selftest_failures(api: dict[str, object]) -> list[str]:
    failures: list[str] = []
    margin_errors = api["acceptance_artifact_direct_margin_left_errors_from_bands"](
        [
            CropBand(30, 300, 24, 44, 900),
            CropBand(29, 145, 70, 82, 300),
            CropBand(108, 282, 113, 126, 520),
            CropBand(149, 322, 156, 170, 620),
        ],
        "target/acceptance/text-regression-crops/direct-html-margin-left.png",
    )
    if margin_errors:
        failures.append("acceptance margin-left scanner must accept expected bands")
    margin_errors = api["acceptance_artifact_direct_margin_left_errors_from_bands"](
        [
            CropBand(30, 300, 24, 44, 900),
            CropBand(29, 145, 70, 82, 300),
            CropBand(55, 220, 113, 126, 520),
            CropBand(149, 322, 156, 170, 620),
        ],
        "target/acceptance/text-regression-crops/direct-html-margin-left.png",
    )
    if not any("80px link" in error for error in margin_errors):
        failures.append("acceptance margin-left scanner must reject wrong link offset")
    table_errors = api["acceptance_artifact_table_section_errors_from_bands"](
        [
            CropBand(10, 158, 10, 28, 687),
            CropBand(9, 145, 63, 77, 589),
            CropBand(25, 540, 108, 118, 350),
            CropBand(25, 558, 144, 158, 457),
            CropBand(25, 598, 181, 195, 563),
            CropBand(25, 576, 218, 232, 521),
            CropBand(25, 564, 255, 267, 418),
            CropBand(3, 228, 319, 337, 981),
            CropBand(19, 530, 369, 382, 284),
            CropBand(18, 522, 407, 416, 210),
            CropBand(19, 538, 443, 456, 386),
            CropBand(3, 192, 506, 524, 831),
        ],
        "target/acceptance/text-regression-crops/table-section.png",
    )
    if table_errors:
        failures.append("acceptance table scanner must accept expected section bands")
    table_errors = api["acceptance_artifact_table_section_errors_from_bands"](
        [
            CropBand(10, 158, 10, 28, 687),
            CropBand(9, 145, 63, 77, 589),
            CropBand(25, 540, 108, 118, 350),
            CropBand(25, 558, 144, 158, 457),
            CropBand(25, 598, 181, 195, 563),
            CropBand(25, 576, 218, 232, 521),
            CropBand(9, 234, 260, 276, 981),
            CropBand(25, 564, 255, 267, 418),
            CropBand(19, 530, 369, 382, 284),
            CropBand(18, 522, 407, 416, 210),
            CropBand(19, 538, 443, 456, 386),
            CropBand(3, 192, 506, 524, 831),
        ],
        "target/acceptance/text-regression-crops/table-section.png",
    )
    if not any("Table with Alignment heading" in error for error in table_errors):
        failures.append("acceptance table scanner must reject heading/table overlap")
    table_errors = api["acceptance_artifact_table_section_errors_from_bands"](
        [
            CropBand(10, 158, 10, 28, 687),
            CropBand(9, 145, 63, 77, 589),
            CropBand(25, 540, 108, 118, 350),
            CropBand(25, 558, 144, 158, 457),
            CropBand(25, 598, 181, 195, 563),
            CropBand(25, 576, 218, 232, 521),
            CropBand(25, 564, 255, 267, 418),
            CropBand(25, 300, 276, 286, 220),
            CropBand(3, 228, 319, 337, 981),
            CropBand(19, 530, 369, 382, 284),
            CropBand(18, 522, 407, 416, 210),
            CropBand(19, 538, 443, 456, 386),
            CropBand(3, 192, 506, 524, 831),
        ],
        "target/acceptance/text-regression-crops/table-section.png",
    )
    if not any("too many table rows" in error for error in table_errors):
        failures.append("acceptance table scanner must reject wrapped table text rows")
    return failures
