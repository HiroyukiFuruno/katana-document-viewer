"""Measure the pinned DOCX/XLSX fidelity reference without host-specific fixes.

LibreOffice is deliberately an external comparison oracle only.  KDV continues
to render DOCX through office2pdf-katana and XLSX through its worker/grid
surface; this script captures those public KDV surfaces and records their
observable difference from the pinned source artifact.
"""
from __future__ import annotations
from pathlib import Path
REPO_ROOT = Path(__file__).resolve().parents[2]
CHANGE_ROOT = REPO_ROOT / "openspec/changes/post-v0-5-5-document-fidelity-regressions"
DEFAULT_REFERENCE = CHANGE_ROOT / "evidence/fidelity-reference.json"
SPREADSHEET_NS = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
NS = {"main": SPREADSHEET_NS}
ENTRYPOINT = Path(__file__).with_name('measure-office-fidelity.py')
