"""Feedback ledger path regression cases."""
from __future__ import annotations

try:
    from scripts.release.dod_config_core import *
    from scripts.release.dod_ledger_contracts import handoff_canonical_feedback_path_errors_from_markdown
except ModuleNotFoundError:
    from dod_config_core import *
    from dod_ledger_contracts import handoff_canonical_feedback_path_errors_from_markdown

def handoff_selftest_failures() -> list[str]:
    failures: list[str] = []
    stale_handoff = f"- {STALE_ROOT_FEEDBACK_LEDGER_PATH}\n"
    if not handoff_canonical_feedback_path_errors_from_markdown(
        "self-test.md", stale_handoff
    ):
        failures.append(
            "handoff feedback ledger scanner must reject stale root user-feedback path"
        )
    canonical_handoff = f"- {CANONICAL_FEEDBACK_LEDGER_RELATIVE_PATH}\n"
    if handoff_canonical_feedback_path_errors_from_markdown(
        "self-test.md", canonical_handoff
    ):
        failures.append(
            "handoff feedback ledger scanner must allow canonical OpenSpec user-feedback path"
        )
    canonical_absolute_handoff = f"- {CANONICAL_FEEDBACK_LEDGER_PATH}\n"
    if handoff_canonical_feedback_path_errors_from_markdown(
        "self-test.md", canonical_absolute_handoff
    ):
        failures.append(
            "handoff feedback ledger scanner must allow canonical absolute user-feedback path"
        )
    return failures
