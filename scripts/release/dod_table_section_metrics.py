"""Table section text-band and row-spacing metrics."""
from __future__ import annotations

import pathlib
import subprocess

try:
    from scripts.release.dod_config_core import ROOT
    from scripts.release.dod_config_geometry_b import *
    from scripts.release.dod_geometry_bands import *
except ModuleNotFoundError:
    from dod_config_core import ROOT
    from dod_config_geometry_b import *
    from dod_geometry_bands import *

def _path_label(path: pathlib.Path) -> str:
    try:
        return str(path.relative_to(ROOT))
    except ValueError:
        return str(path)

def acceptance_artifact_table_section_errors(
    magick: str, path: pathlib.Path
) -> list[str]:
    if not path.is_file() or path.stat().st_size == 0:
        return []
    result = subprocess.run(
        [
            magick,
            str(path),
            "-alpha",
            "off",
            "-colorspace",
            "Gray",
            "-threshold",
            "35%",
            "-define",
            "connected-components:verbose=true",
            "-connected-components",
            "8",
            "null:",
        ],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        check=False,
    )
    if result.returncode != 0:
        return [
            "acceptance artifact table-section crop could not be analyzed: "
            f"{_path_label(path)}."
        ]
    components = connected_component_bands_from_text(result.stdout)
    bands = merge_connected_component_bands(components)
    return acceptance_artifact_table_section_errors_from_bands(
        bands, _path_label(path)
    )


def acceptance_artifact_table_section_errors_from_bands(
    bands: list[CropBand], label: str
) -> list[str]:
    errors: list[str] = []
    sorted_bands = sorted(bands, key=lambda band: (band.min_y, band.min_x))
    if len(sorted_bands) < 10:
        errors.append(
            "acceptance artifact table-section crop missing expected text/table bands: "
            f"{label} has {len(sorted_bands)}, expected at least 10."
        )
        return errors
    located: dict[str, CropBand] = {}
    for name, min_y, max_y in REQUIRED_ACCEPTANCE_TABLE_SECTION_BANDS:
        band = first_band_in_y_range(sorted_bands, min_y, max_y)
        if band is None:
            errors.append(
                "acceptance artifact table-section crop missing expected band: "
                f"{label} missing `{name}` in y={min_y}..{max_y}."
            )
            continue
        located[name] = band
    if errors:
        return errors
    for name, min_y, max_y, min_count, max_count in (
        REQUIRED_ACCEPTANCE_TABLE_SECTION_ROW_COUNTS
    ):
        row_count = len(bands_in_y_range(sorted_bands, min_y, max_y))
        if row_count < min_count:
            errors.append(
                "acceptance artifact table-section crop has too few table rows: "
                f"{label} {name} has {row_count}, expected at least {min_count}."
            )
        if row_count > max_count:
            errors.append(
                "acceptance artifact table-section crop has too many table rows: "
                f"{label} {name} has {row_count}, expected at most {max_count}; "
                "this usually means table text wrapped unexpectedly."
            )
    basic_bottom = located["basic table bottom row"]
    alignment_heading = located["5.2 Table with Alignment heading"]
    alignment_first = located["alignment table first row"]
    alignment_bottom = located["alignment table bottom row"]
    single_heading = located["5.3 Single Row Table heading"]
    if alignment_heading.min_y - basic_bottom.max_y < 30:
        errors.append(
            "acceptance artifact table-section crop has overlapping 5.2 heading/table: "
            f"{label} basic_bottom_y={basic_bottom.max_y} "
            f"alignment_heading_y={alignment_heading.min_y}, expected gap >= 30."
        )
    if alignment_first.min_y - alignment_heading.max_y < 25:
        errors.append(
            "acceptance artifact table-section crop has overlapping alignment table: "
            f"{label} heading_bottom_y={alignment_heading.max_y} "
            f"table_first_y={alignment_first.min_y}, expected gap >= 25."
        )
    if single_heading.min_y - alignment_bottom.max_y < 45:
        errors.append(
            "acceptance artifact table-section crop has overlapping 5.3 heading/table: "
            f"{label} alignment_bottom_y={alignment_bottom.max_y} "
            f"single_heading_y={single_heading.min_y}, expected gap >= 45."
        )
    return errors
