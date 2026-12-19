"""Acceptance-document self-test fixtures."""
from __future__ import annotations

try:
    from scripts.release.dod_acceptance_fixture import *
except ModuleNotFoundError:
    from dod_acceptance_fixture import *

def build_acceptance_cases() -> tuple[str, str, list[tuple[str, str, bool]]]:
    pending = acceptance_document("pending", checked=True, evidence=True)
    accepted_partial = acceptance_document("accepted", checked=False, evidence=True)
    accepted_missing_evidence = acceptance_document("accepted", checked=True, evidence=False)
    accepted_complete = acceptance_document("accepted", checked=True, evidence=True)
    accepted_missing_required_check = accepted_complete.replace(
        "- [x] just storybook\n",
        "",
    )
    accepted_check_mentions_item_after_negation = accepted_complete.replace(
        "- [x] just storybook\n",
        "- [x] not just storybook\n",
    )
    just_storybook_matrix_row = (
        f"| just storybook | {acceptance_matrix_evidence_text('just storybook')} "
        "| human confirmed |\n"
    )
    accepted_missing_matrix_row = accepted_complete.replace(
        just_storybook_matrix_row,
        "",
    )
    accepted_matrix_mentions_item_outside_first_column = accepted_complete.replace(
        just_storybook_matrix_row,
        "| unrelated row | target/release/kdv-storybook --interactive --frames 0; "
        "storybook-entrypoint-check; just storybook gate | human confirmed |\n",
    )
    accepted_with_weak_matrix_evidence = accepted_complete.replace(
        acceptance_matrix_evidence_text("just storybook"),
        "automated gate",
        1,
    )
    accepted_missing_artifact_evidence = accepted_complete.replace(
        "- artifact: target/acceptance/kdv-storybook-acceptance-artifacts.sha256\n",
        "",
    )
    accepted_missing_live_artifact = accepted_complete.replace(
        "- artifact: target/acceptance/kdv-storybook-live-acceptance-artifacts.sha256\n",
        "",
    )
    accepted_with_pending_matrix = accepted_complete.replace(
        "human confirmed",
        "pending user real-machine confirmation",
        1,
    )
    accepted_with_weak_matrix = accepted_complete.replace(
        "human confirmed",
        "looks okay",
        1,
    )
    accepted_bad_timestamp = accepted_complete.replace(
        "- confirmed_at: 2026-06-18T00:00:00+09:00",
        "- confirmed_at: June 18",
    )
    accepted_future_timestamp = accepted_complete.replace(
        "- confirmed_at: 2026-06-18T00:00:00+09:00",
        "- confirmed_at: 2099-01-01T00:00:00+00:00",
    )
    accepted_placeholder_reviewer = accepted_complete.replace(
        "- confirmed_by: hiroyuki_furuno",
        "- confirmed_by: human reviewer",
    )

    cases = [
        ("pending status", pending, True),
        ("accepted with incomplete checklist", accepted_partial, True),
        ("accepted without required checklist row", accepted_missing_required_check, True),
        (
            "accepted with required checklist text after negation",
            accepted_check_mentions_item_after_negation,
            True,
        ),
        ("accepted without required matrix row", accepted_missing_matrix_row, True),
        (
            "accepted with required matrix text outside first column",
            accepted_matrix_mentions_item_outside_first_column,
            True,
        ),
        ("accepted with weak matrix evidence", accepted_with_weak_matrix_evidence, True),
        ("accepted without evidence", accepted_missing_evidence, True),
        ("accepted without artifact evidence", accepted_missing_artifact_evidence, True),
        ("accepted without live artifact evidence", accepted_missing_live_artifact, True),
        ("accepted with pending matrix", accepted_with_pending_matrix, True),
        ("accepted with weak matrix", accepted_with_weak_matrix, True),
        ("accepted with invalid timestamp", accepted_bad_timestamp, True),
        ("accepted with future timestamp", accepted_future_timestamp, True),
        ("accepted with placeholder reviewer", accepted_placeholder_reviewer, True),
        ("accepted complete", accepted_complete, False),
    ]
    return pending, accepted_complete, cases
