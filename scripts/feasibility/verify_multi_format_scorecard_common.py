"""Validate the fixed multi-format feasibility score and release gate."""
from __future__ import annotations
from pathlib import Path
EXPECTED_WEIGHTS = {
    "visual_fidelity": 30,
    "format_coverage": 20,
    "security_isolation": 20,
    "performance": 10,
    "distribution": 10,
    "license": 10,
}
REQUIRED_FORMATS = {"pdf", "docx", "xlsx", "pptx"}
RELEASE_DECISIONS = {"recommended", "approved"}
ENTRYPOINT = Path(__file__).with_name('verify-multi-format-scorecard.py')
