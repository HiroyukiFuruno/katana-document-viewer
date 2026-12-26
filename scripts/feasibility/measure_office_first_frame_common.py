"""Measure cold KDV Office first-frame runs without hiding missing evidence."""
from __future__ import annotations
import re
from pathlib import Path
TRACE_PATTERN = re.compile(
    r"\[KDV_TRACE\]\s+stage=(?P<stage>[A-Za-z0-9_.-]+)"
    r"(?:\s+(?:session|source)=[^\s]+)*\s+elapsed_ms=(?P<elapsed>\d+)"
)
ACCEPTANCE_FIRST_FRAME_PATTERN = re.compile(
    r"\[KDV_ACCEPTANCE\]\s+stage=first_frame\s+elapsed_ms=(?P<elapsed>\d+)"
)
MACOS_RSS_PATTERN = re.compile(r"(?P<bytes>\d+)\s+maximum resident set size", re.IGNORECASE)
LINUX_RSS_PATTERN = re.compile(
    r"Maximum resident set size \(kbytes\):\s*(?P<kilobytes>\d+)", re.IGNORECASE
)
SHA256_PATTERN = re.compile(r"[0-9a-f]{64}\Z")
OFFICE_REQUIRED_STAGES = (
    "office.archive_intake",
    "office.package_parse",
    "office.worker_spawn",
    "office.runtime_init",
    "office.transfer_to_worker",
    "office.conversion",
    "office.parse_layout",
    "office.transfer_from_worker",
    "office.frame_publication",
    "office.raster",
)
ACCEPTANCE_TEST_NAME = "user_supplied_office_fixtures_open_through_the_unified_session"
BASELINE_TEST_NAME = "supplied_pptx_measurement_noop_baseline"
ENTRYPOINT = Path(__file__).with_name('measure-office-first-frame.py')
