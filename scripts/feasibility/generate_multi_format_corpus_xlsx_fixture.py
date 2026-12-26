from __future__ import annotations
from pathlib import Path
from openpyxl import Workbook
from openpyxl.chart import BarChart, Reference
from openpyxl.formatting.rule import ColorScaleRule
from openpyxl.styles import Alignment, Border, Font, PatternFill, Side
from openpyxl.utils import get_column_letter
from generate_multi_format_corpus_common import FIXED_TIME
from generate_multi_format_corpus_zip_normalization import normalize_zip


def create_xlsx(path: Path) -> None:
    workbook = Workbook()
    workbook.properties.title = "KDV XLSX representative"
    workbook.properties.creator = "KDV feasibility"
    workbook.properties.created = FIXED_TIME
    workbook.properties.modified = FIXED_TIME

    sheet = workbook.active
    sheet.title = "Dashboard"
    sheet.sheet_view.showGridLines = False
    sheet.freeze_panes = "A4"
    sheet.merge_cells("A1:F1")
    sheet["A1"] = "Quarterly performance"
    sheet["A1"].font = Font(size=22, bold=True, color="FFFFFF")
    sheet["A1"].fill = PatternFill("solid", fgColor="183B66")
    sheet["A1"].alignment = Alignment(horizontal="center", vertical="center")
    sheet.row_dimensions[1].height = 34

    headers = ["Region", "Q1", "Q2", "Q3", "Total", "Target"]
    for column, value in enumerate(headers, 1):
        cell = sheet.cell(3, column, value)
        cell.font = Font(bold=True, color="FFFFFF")
        cell.fill = PatternFill("solid", fgColor="176B87")
        cell.alignment = Alignment(horizontal="center")

    data = [
        ("North", 120, 132, 148, "=SUM(B4:D4)", 390),
        ("South", 98, 121, 137, "=SUM(B5:D5)", 350),
        ("East", 143, 151, 166, "=SUM(B6:D6)", 430),
        ("West", 88, 105, 119, "=SUM(B7:D7)", 330),
    ]
    thin = Side(style="thin", color="B7C4CE")
    for row_index, row_values in enumerate(data, 4):
        for column, value in enumerate(row_values, 1):
            cell = sheet.cell(row_index, column, value)
            cell.border = Border(left=thin, right=thin, top=thin, bottom=thin)
            if column > 1:
                cell.number_format = '#,##0'

    sheet.conditional_formatting.add(
        "E4:E7",
        ColorScaleRule(
            start_type="min",
            start_color="FCE8E6",
            mid_type="percentile",
            mid_value=50,
            mid_color="FFF4CC",
            end_type="max",
            end_color="D9EAD3",
        ),
    )
    for column, width in enumerate([18, 12, 12, 12, 14, 14], 1):
        sheet.column_dimensions[get_column_letter(column)].width = width

    chart = BarChart()
    chart.title = "Quarter totals"
    chart.y_axis.title = "Units"
    chart.x_axis.title = "Region"
    chart.add_data(Reference(sheet, min_col=5, min_row=3, max_row=7), titles_from_data=True)
    chart.set_categories(Reference(sheet, min_col=1, min_row=4, max_row=7))
    chart.height = 7
    chart.width = 13
    sheet.add_chart(chart, "A10")

    notes = workbook.create_sheet("Notes")
    notes["A1"] = "日本語"
    notes["A2"] = "Formula results require a trusted cached value; KDV does not recalculate."
    notes["A3"] = "Remote resources must not be fetched."
    notes.column_dimensions["A"].width = 72

    workbook.save(path)
    normalize_zip(path)


def create_stress_xlsx(path: Path, rows: int, columns: int) -> None:
    workbook = Workbook(write_only=True)
    sheet = workbook.create_sheet("Cells")
    sheet.append([f"C{column}" for column in range(1, columns + 1)])
    for row in range(1, rows + 1):
        sheet.append([row * column for column in range(1, columns + 1)])
    workbook.save(path)
    normalize_zip(path)
