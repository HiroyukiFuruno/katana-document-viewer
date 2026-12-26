from __future__ import annotations
from pathlib import Path
from pptx import Presentation
from pptx.chart.data import ChartData
from pptx.dml.color import RGBColor as PptxRGBColor
from pptx.enum.chart import XL_CHART_TYPE
from pptx.enum.shapes import MSO_SHAPE
from pptx.enum.text import PP_ALIGN
from pptx.util import Inches as PptxInches
from pptx.util import Pt as PptxPt
from generate_multi_format_corpus_common import FIXED_TIME
from generate_multi_format_corpus_zip_normalization import normalize_zip


def create_pptx(path: Path, image_path: Path) -> None:
    presentation = Presentation()
    presentation.core_properties.title = "KDV PPTX representative"
    presentation.core_properties.author = "KDV feasibility"
    presentation.core_properties.created = FIXED_TIME
    presentation.core_properties.modified = FIXED_TIME
    presentation.slide_width = PptxInches(13.333)
    presentation.slide_height = PptxInches(7.5)

    slide = presentation.slides.add_slide(presentation.slide_layouts[6])
    background = slide.background.fill
    background.solid()
    background.fore_color.rgb = PptxRGBColor(244, 247, 251)

    title_box = slide.shapes.add_textbox(
        PptxInches(0.8), PptxInches(0.5), PptxInches(11.8), PptxInches(0.8)
    )
    title = title_box.text_frame.paragraphs[0]
    title.text = "Presentation layout reference"
    title.font.size = PptxPt(28)
    title.font.bold = True
    title.font.color.rgb = PptxRGBColor(24, 59, 102)

    circle = slide.shapes.add_shape(
        MSO_SHAPE.OVAL,
        PptxInches(0.9),
        PptxInches(1.7),
        PptxInches(2.1),
        PptxInches(2.1),
    )
    circle.fill.solid()
    circle.fill.fore_color.rgb = PptxRGBColor(23, 107, 135)
    circle.line.color.rgb = PptxRGBColor(255, 255, 255)
    circle.text = "1"
    circle.text_frame.paragraphs[0].alignment = PP_ALIGN.CENTER
    circle.text_frame.paragraphs[0].font.size = PptxPt(40)
    circle.text_frame.paragraphs[0].font.bold = True
    circle.text_frame.paragraphs[0].font.color.rgb = PptxRGBColor(255, 255, 255)

    slide.shapes.add_picture(
        str(image_path),
        PptxInches(3.6),
        PptxInches(1.55),
        width=PptxInches(5.2),
    )

    text_box = slide.shapes.add_textbox(
        PptxInches(9.2), PptxInches(1.7), PptxInches(3.2), PptxInches(3.2)
    )
    text_frame = text_box.text_frame
    text_frame.word_wrap = True
    paragraph = text_frame.paragraphs[0]
    paragraph.text = "Layout features"
    paragraph.font.size = PptxPt(22)
    paragraph.font.bold = True
    for text in ["Absolute positioning", "Embedded image", "Japanese 日本語"]:
        item = text_frame.add_paragraph()
        item.text = text
        item.level = 0
        item.font.size = PptxPt(18)

    slide2 = presentation.slides.add_slide(presentation.slide_layouts[6])
    slide2.background.fill.solid()
    slide2.background.fill.fore_color.rgb = PptxRGBColor(255, 255, 255)
    heading = slide2.shapes.add_textbox(
        PptxInches(0.8), PptxInches(0.45), PptxInches(11.8), PptxInches(0.8)
    )
    heading.text_frame.paragraphs[0].text = "Chart and navigation"
    heading.text_frame.paragraphs[0].font.size = PptxPt(28)
    heading.text_frame.paragraphs[0].font.bold = True

    chart_data = ChartData()
    chart_data.categories = ["North", "South", "East", "West"]
    chart_data.add_series("Units", (400, 356, 460, 312))
    slide2.shapes.add_chart(
        XL_CHART_TYPE.COLUMN_CLUSTERED,
        PptxInches(1.2),
        PptxInches(1.5),
        PptxInches(7.1),
        PptxInches(4.8),
        chart_data,
    )
    note = slide2.shapes.add_textbox(
        PptxInches(8.8), PptxInches(2.0), PptxInches(3.4), PptxInches(2.2)
    )
    note.text_frame.paragraphs[0].text = "Animations and transitions are intentionally unsupported."
    note.text_frame.paragraphs[0].font.size = PptxPt(20)

    presentation.save(path)
    normalize_zip(path)
