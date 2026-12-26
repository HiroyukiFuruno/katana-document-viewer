"""Reject untracked or unevidenced non-default-branch pushes."""
from __future__ import annotations
import re
from pathlib import Path
ISSUE_URL = re.compile(
    r"https://github\.com/(?P<repository>[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+)/issues/(?P<number>[1-9][0-9]*)"
)
DEPENDENCY_FILES = {"Cargo.toml", "Cargo.lock"}
REQUIRED_EVIDENCE = {
    "upstream public registry version": re.compile(
        r"(?im)^\s*(?:upstream\s+(?:public\s+)?registry|registry\s+version)\s*:\s*\S+"
    ),
    "API migration note": re.compile(r"(?im)^\s*(?:API\s+)?migration(?:\s+note)?\s*:\s*\S+"),
    "dependency manifest acknowledgement": re.compile(
        r"(?im)^\s*(?:dependency\s+)?manifest\s*:\s*\S+"
    ),
    "lockfile acknowledgement": re.compile(r"(?im)^\s*lockfile\s*:\s*\S+"),
    "verification evidence": re.compile(r"(?im)^\s*(?:verification|validation)\s*:\s*\S+"),
}
ZERO_SHA = "0" * 40
ENTRYPOINT = Path(__file__).with_name('verify-issue-governance.py')
