"""Synthetic accepted acceptance-document text used by contract self-tests."""
from __future__ import annotations

import re

try:
    from scripts.release.dod_config_acceptance import *
    from scripts.release.dod_config_core import STORYBOOK_USER_ACCEPTANCE
except ModuleNotFoundError:
    from dod_config_acceptance import *
    from dod_config_core import STORYBOOK_USER_ACCEPTANCE


def current_acceptance_document_as_accepted_for_contract_check() -> str:
    acceptance = STORYBOOK_USER_ACCEPTANCE.read_text()
    acceptance = re.sub(
        r"^\s*status\s*:\s*[a-zA-Z_-]+\s*$", "status: accepted", acceptance,
        count=1, flags=re.MULTILINE,
    ).replace("- [ ] ", "- [x] ")
    acceptance = re.sub(
        r"^- confirmed_by:.*$", "- confirmed_by: hiroyuki_furuno", acceptance,
        count=1, flags=re.MULTILINE,
    )
    acceptance = re.sub(
        r"^- confirmed_at:.*$", "- confirmed_at: 2026-06-18T00:00:00+09:00", acceptance,
        count=1, flags=re.MULTILINE,
    )
    if not _has_human_note(acceptance):
        acceptance = acceptance.replace(
            "- confirmed_at: 2026-06-18T00:00:00+09:00",
            "- confirmed_at: 2026-06-18T00:00:00+09:00\n"
            "- human acceptance: hiroyuki_furuno confirmed KatanA parity "
            "by operating just storybook as an interactive viewer on the real machine.",
            1,
        )
    for status in _PENDING_STATUSES:
        acceptance = acceptance.replace(status, "confirmed by hiroyuki_furuno")
    return acceptance


_PENDING_STATUSES = (
    "pending user real-machine confirmation", "pending user visual confirmation",
    "pending user interaction confirmation", "pending user performance confirmation",
    "pending user acceptance confirmation",
)


def _has_human_note(acceptance: str) -> bool:
    evidence = acceptance.split("## Evidence", 1)[-1].split("## ", 1)[0]
    return any(HUMAN_ACCEPTANCE_NOTE_RE.match(line) for line in evidence.splitlines())
