"""Native fullscreen and headless-acceptance ledger cases."""
from __future__ import annotations

try:
    from scripts.release.dod_config_core import STORYBOOK_USER_ACCEPTANCE
except ModuleNotFoundError:
    from dod_config_core import STORYBOOK_USER_ACCEPTANCE

def native_headless_selftest_failures(api: dict[str, object]) -> list[str]:
    failures: list[str] = []
    stale_native_fullscreen_ledger = (
        "- [/] 現行対応: Storybook host は fullscreen event を "
        "live OS window に反映するだけ。\n"
    )
    if not api["native_fullscreen_ledger_contradiction_errors_from_markdown"](
        "self-test.md", stale_native_fullscreen_ledger
    ):
        failures.append(
            "native fullscreen ledger scanner must reject current OS-window sync claims"
        )
    historical_native_fullscreen_ledger = (
        "- [/] 2026-06-22 historical / superseded: fullscreen event を "
        "native fullscreen host へ同期した案は撤回済み。\n"
    )
    if api["native_fullscreen_ledger_contradiction_errors_from_markdown"](
        "self-test.md", historical_native_fullscreen_ledger
    ):
        failures.append(
            "native fullscreen ledger scanner must allow historical superseded notes"
        )
    current_native_fullscreen_ledger_errors = api["native_fullscreen_ledger_contradiction_errors"]()
    if current_native_fullscreen_ledger_errors:
        failures.append(
            "current ledger must not claim native fullscreen sync as current behavior: "
            + "; ".join(current_native_fullscreen_ledger_errors[:5])
        )
    headless_current_section = """# Storybook User Acceptance

status: pending

Accepted release の更新条件:

- `/opt/homebrew/bin/rtk just storybook-release-acceptance-artifacts` を再実行し、静的 screenshot review artifact と headless live-acceptance artifact を一括で最新化する。
- `/opt/homebrew/bin/rtk just storybook-live-acceptance-artifact` を再実行し、KUC 実 UI tree 由来の Dark toggle typed action、dark/light screenshot、checksum manifest を headless に最新化する。

## Acceptance Procedure

1. live acceptance artifact は KUC 実 UI tree 由来の Dark toggle hit/action/state/rerender を headless に検証する補助証跡であり、human acceptance の代替ではない。

## Evidence

- 2026-06-20 historical: live OS artifact used CoreGraphics and screencapture.
"""
    if api["headless_live_acceptance_contract_errors"](headless_current_section):
        failures.append(
            "headless live acceptance scanner must allow historical live OS notes "
            "outside the current acceptance section"
        )
    stale_headless_current_section = headless_current_section.replace(
        "headless live-acceptance artifact",
        "live OS artifact",
        1,
    )
    if not api["headless_live_acceptance_contract_errors"](stale_headless_current_section):
        failures.append(
            "headless live acceptance scanner must reject current live OS artifact wording"
        )
    current_headless_live_acceptance_errors = api["headless_live_acceptance_contract_errors"](
        STORYBOOK_USER_ACCEPTANCE.read_text(encoding="utf-8")
        if STORYBOOK_USER_ACCEPTANCE.exists()
        else ""
    )
    if current_headless_live_acceptance_errors:
        failures.append(
            "current storybook-user-acceptance.md must describe headless live "
            "acceptance as the current automated aid: "
            + "; ".join(current_headless_live_acceptance_errors[:5])
        )
    return failures
