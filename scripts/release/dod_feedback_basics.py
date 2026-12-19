"""DoD feedback ledger primitives."""
from __future__ import annotations

import re

try:
    from scripts.release.dod_config_core import (
        ACCEPTANCE_STATUS_RE,
        OPEN_CHECKLIST_RE,
    )
except ModuleNotFoundError:
    from dod_config_core import ACCEPTANCE_STATUS_RE, OPEN_CHECKLIST_RE


def open_checklist_items(markdown: str) -> list[str]:
    return OPEN_CHECKLIST_RE.findall(markdown)


def open_feedback_item_ids(feedback: str) -> set[str]:
    ids: set[str] = set()
    for item in open_checklist_items(feedback):
        match = re.match(r"^- \[ \] (?P<id>UF-\d+):", item)
        if match:
            ids.add(match.group("id"))
    return ids


def acceptance_status(acceptance: str) -> str:
    for line in acceptance.splitlines():
        match = ACCEPTANCE_STATUS_RE.match(line)
        if match:
            return match.group("status")
    return ""
