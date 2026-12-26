from __future__ import annotations
import json
import os
from pathlib import Path
from typing import Any
from measure_office_fidelity_common import REPO_ROOT
from measure_office_fidelity_runtime import FidelityError
from measure_office_fidelity_images import difference_bbox
from measure_office_fidelity_images import geometry_text
from measure_office_fidelity_images import image_dimensions
from measure_office_fidelity_images import normalized_compare_metric
from measure_office_fidelity_runtime import require_tool, run
from measure_office_fidelity_images import sha256_file


def capture_candidate(workdir: Path) -> dict[str, Any]:
    output = workdir / "candidate"
    environment = os.environ.copy()
    environment["KDV_FIDELITY_OUTPUT_DIR"] = str(output)
    run(
        [
            require_tool("cargo"),
            "test",
            "-p",
            "katana-document-viewer",
            "--test",
            "office_fidelity_capture",
            "--locked",
            "capture_representative_office_fidelity_candidate",
            "--",
            "--ignored",
            "--nocapture",
            "--test-threads=1",
        ],
        cwd=REPO_ROOT,
        env=environment,
    )
    candidate = output / "candidate.json"
    if not candidate.is_file():
        raise FidelityError("KDV candidate capture did not produce candidate.json")
    try:
        return json.loads(candidate.read_text(encoding="utf-8")) | {"_output": str(output)}
    except json.JSONDecodeError as error:
        raise FidelityError(f"KDV candidate capture is not JSON: {candidate}") from error


def docx_measure(candidate: dict[str, Any], source: dict[str, Any], workdir: Path) -> dict[str, Any]:
    candidate_document = candidate.get("docx")
    if not isinstance(candidate_document, dict):
        raise FidelityError("candidate capture has no DOCX section")
    candidate_pages = candidate_document.get("pages")
    if not isinstance(candidate_pages, list):
        raise FidelityError("candidate DOCX section has no page list")
    candidate_root = Path(str(candidate["_output"])) / "docx"
    comparisons = []
    for index, (candidate_page, reference_page) in enumerate(zip(candidate_pages, source["pages"])):
        if not isinstance(candidate_page, dict):
            raise FidelityError(f"candidate DOCX page {index} is not an object")
        image_name = candidate_page.get("image")
        if not isinstance(image_name, str):
            raise FidelityError(f"candidate DOCX page {index} has no raster name")
        candidate_image = candidate_root / image_name
        if not candidate_image.is_file():
            raise FidelityError(f"candidate DOCX raster is absent: {candidate_image}")
        candidate_size = image_dimensions(candidate_image)
        reference_size = image_dimensions(reference_page)
        normalized = workdir / f"candidate-docx-{index:04}.png"
        run(
            [
                require_tool("magick"),
                str(candidate_image),
                "-resize",
                f"{reference_size[0]}x{reference_size[1]}!",
                str(normalized),
            ]
        )
        comparisons.append(
            {
                "index": index,
                "candidate_sha256": sha256_file(candidate_image),
                "reference_sha256": sha256_file(reference_page),
                "candidate_native_dimensions": list(candidate_size),
                "reference_dimensions": list(reference_size),
                "width_delta": candidate_size[0] - reference_size[0],
                "height_delta": candidate_size[1] - reference_size[1],
                "candidate_foreground_bbox": geometry_text(candidate_image, fuzz="5%"),
                "reference_foreground_bbox": geometry_text(reference_page, fuzz="5%"),
                "difference_bbox_after_normalization": difference_bbox(normalized, reference_page),
                "normalized_mae": normalized_compare_metric("MAE", normalized, reference_page),
                "normalized_rmse": normalized_compare_metric("RMSE", normalized, reference_page),
            }
        )
    if len(candidate_pages) != len(source["pages"]):
        raise FidelityError(
            f"DOCX page count differs: candidate={len(candidate_pages)}, source={len(source['pages'])}"
        )
    return {
        "source_page_count": len(source["pages"]),
        "candidate_page_count": len(candidate_pages),
        "page_count_delta": len(candidate_pages) - len(source["pages"]),
        "baseline_score": {"normalized_mae": 0.0, "normalized_rmse": 0.0},
        "candidate_score": {
            "mean_normalized_mae": sum(page["normalized_mae"] for page in comparisons) / len(comparisons),
            "mean_normalized_rmse": sum(page["normalized_rmse"] for page in comparisons) / len(comparisons),
        },
        "pages": comparisons,
    }
