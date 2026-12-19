"""Direct HTML margin geometry checks."""
from __future__ import annotations

import pathlib
import subprocess

try:
    from scripts.release.dod_config_core import ROOT
    from scripts.release.dod_geometry_bands import *
except ModuleNotFoundError:
    from dod_config_core import ROOT
    from dod_geometry_bands import *

def _path_label(path: pathlib.Path) -> str:
    try:
        return str(path.relative_to(ROOT))
    except ValueError:
        return str(path)

def acceptance_artifact_direct_margin_left_errors(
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
            "acceptance artifact direct margin-left crop could not be analyzed: "
            f"{_path_label(path)}."
        ]
    components = connected_component_bands_from_text(result.stdout)
    bands = merge_connected_component_bands(components)
    return acceptance_artifact_direct_margin_left_errors_from_bands(
        bands, _path_label(path)
    )


def acceptance_artifact_direct_margin_left_errors_from_bands(
    bands: list[CropBand], label: str
) -> list[str]:
    if len(bands) < 4:
        return [
            "acceptance artifact direct margin-left crop missing expected text bands: "
            f"{label} has {len(bands)}, expected at least 4."
        ]
    baseline = bands[1]
    indented_link = bands[2]
    indented_text = bands[3]
    link_delta = indented_link.min_x - baseline.min_x
    text_delta = indented_text.min_x - baseline.min_x
    text_over_link_delta = indented_text.min_x - indented_link.min_x
    errors: list[str] = []
    if link_delta < 75 or link_delta > 85:
        errors.append(
            "acceptance artifact direct margin-left crop has wrong 80px link offset: "
            f"{label} baseline_x={baseline.min_x} link_x={indented_link.min_x} "
            f"delta={link_delta}, expected 75..85."
        )
    if text_delta < 115 or text_delta > 125:
        errors.append(
            "acceptance artifact direct margin-left crop has wrong 120px text offset: "
            f"{label} baseline_x={baseline.min_x} text_x={indented_text.min_x} "
            f"delta={text_delta}, expected 115..125."
        )
    if text_over_link_delta < 35 or text_over_link_delta > 45:
        errors.append(
            "acceptance artifact direct margin-left crop has wrong link-to-text offset: "
            f"{label} link_x={indented_link.min_x} text_x={indented_text.min_x} "
            f"delta={text_over_link_delta}, expected 35..45."
        )
    return errors
