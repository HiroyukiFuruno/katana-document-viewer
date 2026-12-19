"""Table-grid geometry regression cases."""
from __future__ import annotations

try:
    from scripts.release.dod_config_geometry_b import *
    from scripts.release.dod_geometry_bands import CropBand
except ModuleNotFoundError:
    from dod_config_geometry_b import *
    from dod_geometry_bands import CropBand

def table_grid_selftest_failures(api: dict[str, object]) -> list[str]:
    failures: list[str] = []
    table_grid_thresholds = {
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
        ) in REQUIRED_ACCEPTANCE_TABLE_GRID_COMPONENTS
    }
    table_grid_errors = api["acceptance_artifact_table_grid_errors_from_values"](
        {
            "target/acceptance/text-regression-crops/table-section.png:basic table grid": (
                2,
                725,
                101,
                285,
                5_060,
            ),
            "target/acceptance/text-regression-crops/table-section.png:alignment table grid": (
                2,
                725,
                362,
                472,
                3_324,
            ),
            "target/acceptance/text-regression-crops/table-section.png:single-row table grid": (
                2,
                725,
                549,
                606,
                2_282,
            ),
        },
        table_grid_thresholds,
    )
    if table_grid_errors:
        failures.append("acceptance table grid scanner must accept expected grid geometry")
    displaced = CropBand(2, 725, 544, 601, 2282)
    if api["locate_table_grid_component"]([displaced], 546, 552, 55, 61) is not displaced:
        failures.append("acceptance table grid scanner must report displaced grid position")
    if api["locate_table_grid_component"]([displaced, displaced], 546, 552, 55, 61) is not None:
        failures.append("acceptance table grid scanner must reject ambiguous displaced grids")
    table_grid_errors = api["acceptance_artifact_table_grid_errors_from_values"](
        {
            "target/acceptance/text-regression-crops/table-section.png:basic table grid": (
                8,
                500,
                100,
                410,
                3_100,
            ),
            "target/acceptance/text-regression-crops/table-section.png:alignment table grid": (
                2,
                725,
                362,
                472,
                3_324,
            ),
            "target/acceptance/text-regression-crops/table-section.png:single-row table grid": (
                2,
                725,
                549,
                606,
                2_282,
            ),
        },
        table_grid_thresholds,
    )
    if not any("wrong table grid width" in error for error in table_grid_errors):
        failures.append("acceptance table grid scanner must reject clipped columns")
    table_grid_errors = api["acceptance_artifact_table_grid_errors_from_values"](
        {
            "target/acceptance/text-regression-crops/table-section.png:basic table grid": (
                2,
                725,
                130,
                314,
                5_060,
            ),
            "target/acceptance/text-regression-crops/table-section.png:alignment table grid": (
                2,
                725,
                362,
                472,
                3_324,
            ),
            "target/acceptance/text-regression-crops/table-section.png:single-row table grid": (
                2,
                725,
                549,
                606,
                2_282,
            ),
        },
        table_grid_thresholds,
    )
    if not any("wrong table grid y position" in error for error in table_grid_errors):
        failures.append("acceptance table grid scanner must reject shifted grid")
    table_grid_errors = api["acceptance_artifact_table_grid_errors_from_values"](
        {
            "target/acceptance/text-regression-crops/table-section.png:basic table grid": (
                2, 725, 101, 285, 4_600,
            ),
            "target/acceptance/text-regression-crops/table-section.png:alignment table grid": (
                2, 725, 362, 472, 3_324,
            ),
            "target/acceptance/text-regression-crops/table-section.png:single-row table grid": (
                2, 725, 549, 606, 2_282,
            ),
        },
        table_grid_thresholds,
    )
    if not any("wrong table grid area" in error for error in table_grid_errors):
        failures.append("acceptance table grid scanner must reject missing border area")
    return failures
