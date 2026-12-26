from __future__ import annotations
from pathlib import Path
from typing import Any
from measure_office_fidelity_runtime import FidelityError
from measure_office_fidelity_runtime import require_tool, run
from measure_office_fidelity_images import geometry_text
from measure_office_fidelity_images import image_dimensions
from measure_office_fidelity_images import sha256_file


def convert_source_fixture(
    fixture: Path,
    *,
    workdir: Path,
    label: str,
    dpi: int,
) -> dict[str, Any]:
    output_dir = workdir / f"source-{label}"
    raster_dir = workdir / f"source-{label}-raster"
    output_dir.mkdir()
    raster_dir.mkdir()
    run(
        [
            require_tool("soffice"),
            "--headless",
            "--convert-to",
            "pdf",
            "--outdir",
            str(output_dir),
            str(fixture),
        ]
    )
    pdf = output_dir / f"{fixture.stem}.pdf"
    if not pdf.is_file():
        raise FidelityError(f"source renderer did not produce {pdf.name}")
    prefix = raster_dir / "page"
    run([require_tool("pdftoppm"), "-png", "-r", str(dpi), str(pdf), str(prefix)])
    pages = sorted(raster_dir.glob("page-*.png"))
    if not pages:
        raise FidelityError(f"rasterizer produced no pages for {fixture.name}")
    return {
        "pdf": pdf,
        "pages": pages,
        "pdf_sha256": sha256_file(pdf),
        "page_artifacts": [
            {
                "name": page.name,
                "sha256": sha256_file(page),
                "dimensions": list(image_dimensions(page)),
                "foreground_bbox": geometry_text(page, fuzz="5%"),
            }
            for page in pages
        ],
    }
