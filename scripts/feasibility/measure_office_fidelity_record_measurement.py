from __future__ import annotations
import json
import tempfile
from datetime import datetime, timezone
from pathlib import Path
from typing import Any
from measure_office_fidelity_common import REPO_ROOT
from measure_office_fidelity_runtime import FidelityError
from measure_office_fidelity_office_conversion import convert_source_fixture
from measure_office_fidelity_docx_measurement import capture_candidate, docx_measure
from measure_office_fidelity_xlsx_source_analysis import source_xlsx
from measure_office_fidelity_xlsx_render_measurement import xlsx_measure
from measure_office_fidelity_source_contract import expected_source_pages, fixture_from_reference, load_reference, validate_source
from measure_office_fidelity_images import sha256_file


def tolerance_failures(reference: dict[str, Any], result: dict[str, Any]) -> list[str]:
    tolerances = reference.get("tolerances")
    if not isinstance(tolerances, dict):
        raise FidelityError("reference config has no recorded tolerances")
    docx_tolerance = tolerances.get("docx")
    xlsx_tolerance = tolerances.get("xlsx")
    if not isinstance(docx_tolerance, dict) or not isinstance(xlsx_tolerance, dict):
        raise FidelityError("reference config docx/xlsx tolerances are invalid")
    failures = []
    docx = result["fixtures"]["docx"]["comparison"]
    score = docx["candidate_score"]
    for key, actual in (
        ("max_mean_normalized_mae", score["mean_normalized_mae"]),
        ("max_mean_normalized_rmse", score["mean_normalized_rmse"]),
        ("max_page_count_delta", abs(docx["page_count_delta"])),
        (
            "max_native_width_delta",
            max(abs(int(page["width_delta"])) for page in docx["pages"]),
        ),
        (
            "max_native_height_delta",
            max(abs(int(page["height_delta"])) for page in docx["pages"]),
        ),
    ):
        expected = docx_tolerance.get(key)
        if not isinstance(expected, (int, float)):
            raise FidelityError(f"reference config docx tolerance is missing {key}")
        if actual > expected:
            failures.append(f"docx {key}: actual={actual}, allowed={expected}")
    xlsx = result["fixtures"]["xlsx"]["comparison"]
    for key, actual in (
        ("max_worksheet_count_delta", abs(xlsx["worksheet_count_delta"])),
        ("max_text_missing_count", xlsx["totals"]["text_missing_count"]),
        ("max_text_mismatch_count", xlsx["totals"]["text_mismatch_count"]),
        ("max_font_missing_count", xlsx["totals"]["font_missing_count"]),
        ("max_font_difference_count", xlsx["totals"]["font_difference_count"]),
        ("max_fill_missing_count", xlsx["totals"]["fill_missing_count"]),
        ("max_fill_difference_count", xlsx["totals"]["fill_difference_count"]),
        (
            "max_border_metadata_missing_count",
            xlsx["totals"]["border_metadata_missing_count"],
        ),
        ("max_border_difference_count", xlsx["totals"]["border_difference_count"]),
        ("max_border_visual_missing_count", xlsx["border_visual_missing_count"]),
        ("max_merged_cell_missing_count", xlsx["totals"]["merged_cell_missing_count"]),
        (
            "max_pagination_missing_page_surface_count",
            xlsx["pagination_missing_page_surface_count"],
        ),
    ):
        expected = xlsx_tolerance.get(key)
        if not isinstance(expected, int):
            raise FidelityError(f"reference config xlsx tolerance is missing {key}")
        if actual > expected:
            failures.append(f"xlsx {key}: actual={actual}, allowed={expected}")
    for track_key in ("row_track_mean_absolute_delta", "column_track_mean_absolute_delta"):
        expected = xlsx_tolerance.get(f"max_{track_key}")
        if not isinstance(expected, (int, float)):
            raise FidelityError(f"reference config xlsx tolerance is missing max_{track_key}")
        values = [sheet[track_key] for sheet in xlsx["sheets"]]
        if any(value is None for value in values):
            failures.append(f"xlsx {track_key}: candidate did not expose every source track")
        elif max(float(value) for value in values) > expected:
            failures.append(
                f"xlsx {track_key}: actual={max(float(value) for value in values)}, allowed={expected}"
            )
    return failures


def measure(reference_path: Path) -> dict[str, Any]:
    reference = load_reference(reference_path)
    renderer, rasterizer = validate_source(reference)
    docx_path, docx_config = fixture_from_reference(reference, "docx")
    xlsx_path, xlsx_config = fixture_from_reference(reference, "xlsx")
    with tempfile.TemporaryDirectory(prefix="kdv-office-fidelity-") as temporary:
        workdir = Path(temporary)
        docx_source = convert_source_fixture(
            docx_path, workdir=workdir, label="docx", dpi=int(rasterizer["dpi"])
        )
        xlsx_source_artifact = convert_source_fixture(
            xlsx_path, workdir=workdir, label="xlsx", dpi=int(rasterizer["dpi"])
        )
        expected_source_pages(docx_config, docx_source, "docx")
        expected_source_pages(xlsx_config, xlsx_source_artifact, "xlsx")
        candidate = capture_candidate(workdir)
        docx_comparison = docx_measure(candidate, docx_source, workdir)
        candidate_projection = reference.get("candidate_projection")
        if not isinstance(candidate_projection, dict):
            raise FidelityError("reference config lacks candidate projection capabilities")
        xlsx_comparison = xlsx_measure(
            source_xlsx(xlsx_path),
            candidate.get("xlsx", {}),
            len(xlsx_source_artifact["pages"]),
            bool(candidate_projection.get("custom_cell_border_rendering")),
        )
        result = {
            "schema_version": 1,
            "generated_at": datetime.now(timezone.utc).isoformat(),
            "reference_config": {
                "path": str(reference_path.relative_to(REPO_ROOT)),
                "sha256": sha256_file(reference_path),
            },
            "source_renderer": {
                "command": renderer["command"],
                "version": renderer["version"],
                "comparison_only": bool(renderer.get("comparison_only")),
            },
            "rasterizer": {
                "command": rasterizer["command"],
                "dpi": rasterizer["dpi"],
            },
            "fixtures": {
                "docx": {
                    "path": docx_config["path"],
                    "sha256": sha256_file(docx_path),
                    "source_artifact": {
                        "pdf_sha256": docx_source["pdf_sha256"],
                        "pages": docx_source["page_artifacts"],
                    },
                    "comparison": docx_comparison,
                },
                "xlsx": {
                    "path": xlsx_config["path"],
                    "sha256": sha256_file(xlsx_path),
                    "source_artifact": {
                        "pdf_sha256": xlsx_source_artifact["pdf_sha256"],
                        "pages": xlsx_source_artifact["page_artifacts"],
                    },
                    "comparison": xlsx_comparison,
                },
            },
        }
    return result


def verify_record(reference_path: Path, record_path: Path) -> None:
    reference = load_reference(reference_path)
    try:
        result = json.loads(record_path.read_text(encoding="utf-8"))
    except FileNotFoundError as error:
        raise FidelityError(f"fidelity record is missing: {record_path}") from error
    except json.JSONDecodeError as error:
        raise FidelityError(f"fidelity record is not JSON: {record_path}") from error
    if result.get("schema_version") != 1:
        raise FidelityError("fidelity record schema_version must be 1")
    if result.get("reference_config", {}).get("sha256") != sha256_file(reference_path):
        raise FidelityError("fidelity record does not match the pinned reference config")
    for kind in ("docx", "xlsx"):
        fixture, _ = fixture_from_reference(reference, kind)
        recorded = result.get("fixtures", {}).get(kind, {}).get("sha256")
        if recorded != sha256_file(fixture):
            raise FidelityError(f"fidelity record {kind} hash does not match the pinned fixture")
    failures = tolerance_failures(reference, result)
    if failures:
        raise FidelityError("recorded fidelity baseline exceeds tolerance:\n" + "\n".join(failures))
