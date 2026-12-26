from __future__ import annotations
import argparse
from pathlib import Path
from generate_multi_format_corpus_docx_fixture import create_docx
from generate_multi_format_corpus_docx_fixture import create_external_image_docx
from generate_multi_format_corpus_docx_fixture import create_macro_marker_docx
from generate_multi_format_corpus_docx_fixture import create_oversized_docx
from generate_multi_format_corpus_pptx_fixture import create_pptx
from generate_multi_format_corpus_image_fixture import create_reference_image
from generate_multi_format_corpus_xlsx_fixture import create_stress_xlsx
from generate_multi_format_corpus_xlsx_fixture import create_xlsx
from generate_multi_format_corpus_manifest import write_manifest


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("output", type=Path)
    parser.add_argument("--stress-rows", type=int, default=5000)
    parser.add_argument("--stress-columns", type=int, default=20)
    args = parser.parse_args()

    args.output.mkdir(parents=True, exist_ok=True)
    image_path = args.output / "reference-shapes.png"
    create_reference_image(image_path)
    docx_path = args.output / "representative.docx"
    create_docx(docx_path, image_path)
    create_external_image_docx(docx_path, args.output / "external-image.docx")
    create_macro_marker_docx(docx_path, args.output / "macro-marker.docx")
    create_oversized_docx(docx_path, args.output / "oversized-document.docx")
    create_xlsx(args.output / "representative.xlsx")
    create_stress_xlsx(
        args.output / "stress-100k-cells.xlsx",
        args.stress_rows,
        args.stress_columns,
    )
    create_pptx(args.output / "representative.pptx", image_path)
    write_manifest(args.output)
