from __future__ import annotations
from pathlib import Path
from lxml import etree as LET
from docx import Document
from docx.enum.section import WD_ORIENT
from docx.enum.text import WD_ALIGN_PARAGRAPH
from docx.shared import Inches, Pt, RGBColor
from generate_multi_format_corpus_common import DRAWINGML_NS, FIXED_TIME, OFFICE_REL_NS, PACKAGE_REL_NS, WORD_NS
from generate_multi_format_corpus_zip_normalization import normalize_zip
from generate_multi_format_corpus_zip_normalization import rewrite_zip


def create_docx(path: Path, image_path: Path) -> None:
    document = Document()
    document.core_properties.title = "KDV DOCX representative"
    document.core_properties.author = "KDV feasibility"
    document.core_properties.created = FIXED_TIME
    document.core_properties.modified = FIXED_TIME

    section = document.sections[0]
    section.orientation = WD_ORIENT.LANDSCAPE
    section.page_width = Inches(11.69)
    section.page_height = Inches(8.27)
    section.top_margin = Inches(0.6)
    section.bottom_margin = Inches(0.6)
    section.left_margin = Inches(0.7)
    section.right_margin = Inches(0.7)

    header = section.header.paragraphs[0]
    header.text = "KDV multi-format feasibility"
    header.alignment = WD_ALIGN_PARAGRAPH.RIGHT

    title = document.add_heading("Word layout reference", level=0)
    title.alignment = WD_ALIGN_PARAGRAPH.CENTER
    title.runs[0].font.color.rgb = RGBColor(24, 59, 102)

    paragraph = document.add_paragraph()
    paragraph.add_run("Mixed formatting: ").bold = True
    italic = paragraph.add_run("italic")
    italic.italic = True
    paragraph.add_run(", Japanese 日本語, emoji ✓, and a long line that exercises wrapping.")

    table = document.add_table(rows=4, cols=3)
    table.style = "Table Grid"
    values = [
        ("Feature", "Value", "Status"),
        ("Typography", "18 pt / bold", "Ready"),
        ("Table", "Merged-independent", "Ready"),
        ("External link", "https://example.invalid/", "Blocked"),
    ]
    for row, row_values in zip(table.rows, values):
        for cell, value in zip(row.cells, row_values):
            cell.text = value
    for cell in table.rows[0].cells:
        for run in cell.paragraphs[0].runs:
            run.bold = True

    document.add_picture(str(image_path), width=Inches(4.2))
    caption = document.add_paragraph("Figure 1: deterministic geometry reference")
    caption.alignment = WD_ALIGN_PARAGRAPH.CENTER
    for run in caption.runs:
        run.font.size = Pt(10)

    document.add_page_break()
    document.add_heading("Second page", level=1)
    document.add_paragraph(
        "The second page verifies page breaks, headers, margins, and navigation."
    )
    footer = section.footer.paragraphs[0]
    footer.text = "KDV fixture"
    footer.alignment = WD_ALIGN_PARAGRAPH.CENTER

    document.save(path)
    normalize_zip(path)


def create_external_image_docx(source: Path, path: Path) -> None:
    path.write_bytes(source.read_bytes())

    def transform(members: dict[str, bytes]) -> None:
        document = LET.fromstring(members["word/document.xml"])
        blip = document.find(f".//{{{DRAWINGML_NS}}}blip")
        if blip is None:
            raise RuntimeError("embedded image relationship was not found")
        embed_key = f"{{{OFFICE_REL_NS}}}embed"
        link_key = f"{{{OFFICE_REL_NS}}}link"
        relationship_id = blip.attrib.pop(embed_key)
        blip.attrib[link_key] = relationship_id
        members["word/document.xml"] = LET.tostring(document, encoding="utf-8")

        relationships = LET.fromstring(members["word/_rels/document.xml.rels"])
        relationship = relationships.find(
            f"./{{{PACKAGE_REL_NS}}}Relationship[@Id='{relationship_id}']"
        )
        if relationship is None:
            raise RuntimeError("image relationship was not found")
        relationship.attrib["Target"] = (
            "http://127.0.0.1:43127/kdv-external-reference.png"
        )
        relationship.attrib["TargetMode"] = "External"
        members["word/_rels/document.xml.rels"] = LET.tostring(
            relationships, encoding="utf-8"
        )

    rewrite_zip(path, transform)


def create_macro_marker_docx(source: Path, path: Path) -> None:
    path.write_bytes(source.read_bytes())

    def transform(members: dict[str, bytes]) -> None:
        members["word/vbaProject.bin"] = b"KDV-MACRO-MARKER"

    rewrite_zip(path, transform)


def create_oversized_docx(source: Path, path: Path) -> None:
    path.write_bytes(source.read_bytes())

    def transform(members: dict[str, bytes]) -> None:
        document = LET.fromstring(members["word/document.xml"])
        body = document.find(f".//{{{WORD_NS}}}body")
        if body is None:
            raise RuntimeError("document body was not found")
        paragraph = LET.Element(f"{{{WORD_NS}}}p")
        run = LET.SubElement(paragraph, f"{{{WORD_NS}}}r")
        text = LET.SubElement(run, f"{{{WORD_NS}}}t")
        text.text = "A" * (32 * 1024 * 1024)
        body.insert(max(len(body) - 1, 0), paragraph)
        members["word/document.xml"] = LET.tostring(document, encoding="utf-8")

    rewrite_zip(path, transform)
