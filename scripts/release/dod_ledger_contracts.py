"""Release handoff and headless ledger contracts."""
from __future__ import annotations

import re
import sys

try:
    from scripts.release.dod_config_core import *
    from scripts.release.dod_config_live import *
except ModuleNotFoundError:
    from dod_config_core import *
    from dod_config_live import *

def handoff_feedback_ledger_text() -> str:
    chunks: list[str] = []
    for path in HANDOFF_FEEDBACK_LEDGER_FILES:
        if path.exists():
            chunks.append(path.read_text(encoding="utf-8"))
    return "\n".join(chunks)


def handoff_canonical_feedback_path_errors() -> list[str]:
    errors: list[str] = []
    for path in HANDOFF_FEEDBACK_LEDGER_FILES:
        label = path.relative_to(ROOT).as_posix()
        if not path.exists():
            errors.append(f"{label} is missing.")
            continue
        errors.extend(
            handoff_canonical_feedback_path_errors_from_markdown(
                label,
                path.read_text(encoding="utf-8"),
            )
        )
    return errors


def handoff_canonical_feedback_path_errors_from_markdown(
    label: str, markdown: str
) -> list[str]:
    errors: list[str] = []
    has_canonical_feedback_path = (
        CANONICAL_FEEDBACK_LEDGER_RELATIVE_PATH in markdown
        or CANONICAL_FEEDBACK_LEDGER_PATH in markdown
    )
    if not has_canonical_feedback_path:
        errors.append(
            f"{label} must reference canonical feedback ledger "
            f"{CANONICAL_FEEDBACK_LEDGER_RELATIVE_PATH}."
        )
    stale_root_feedback_paths = [
        match.group("path")
        for match in re.finditer(
            r"(?P<path>(?:[A-Za-z0-9_./~:-]+/)?user-feedback-todo\.md)",
            markdown,
        )
        if CANONICAL_FEEDBACK_LEDGER_RELATIVE_PATH not in match.group("path")
    ]
    if STALE_ROOT_FEEDBACK_LEDGER_PATH in markdown or stale_root_feedback_paths:
        errors.append(
            f"{label} must not reference stale root feedback ledger "
            f"{STALE_ROOT_FEEDBACK_LEDGER_PATH}."
        )
    return errors


def print_open_checklist_items(label: str, items: list[str]) -> None:
    print(f"{label}: {len(items)}", file=sys.stderr)
    for item in items:
        print(f"- {item.removeprefix('- ')}", file=sys.stderr)


def native_fullscreen_ledger_contradiction_errors() -> list[str]:
    errors: list[str] = []
    for path in NATIVE_FULLSCREEN_LEDGER_FILES:
        if not path.exists():
            continue
        errors.extend(
            native_fullscreen_ledger_contradiction_errors_from_markdown(
                path.relative_to(ROOT).as_posix(), path.read_text(encoding="utf-8")
            )
        )
    return errors


def native_fullscreen_ledger_contradiction_errors_from_markdown(
    label: str, markdown: str
) -> list[str]:
    errors: list[str] = []
    for index, line in enumerate(markdown.splitlines(), start=1):
        if native_fullscreen_ledger_line_is_allowed(line):
            continue
        for pattern in NATIVE_FULLSCREEN_STALE_LEDGER_PATTERNS:
            if pattern.search(line):
                errors.append(
                    f"{label}:{index} claims diagram fullscreen uses native OS fullscreen: "
                    f"{line.strip()}"
                )
                break
    return errors


def native_fullscreen_ledger_line_is_allowed(line: str) -> bool:
    return any(marker in line for marker in NATIVE_FULLSCREEN_LEDGER_ALLOW_MARKERS)


def headless_live_acceptance_contract_errors(acceptance: str) -> list[str]:
    current_section = acceptance.split("## Evidence", 1)[0]
    errors = [
        f"storybook-user-acceptance.md current section missing `{token}`."
        for token in HEADLESS_LIVE_ACCEPTANCE_CURRENT_REQUIRED_TOKENS
        if token not in current_section
    ]
    for pattern in HEADLESS_LIVE_ACCEPTANCE_CURRENT_STALE_PATTERNS:
        if pattern.search(current_section):
            errors.append(
                "storybook-user-acceptance.md current section must describe "
                f"headless live-acceptance, not `{pattern.pattern}`."
            )
    return errors
