from __future__ import annotations
from typing import Any
from verify_multi_format_scorecard_common import EXPECTED_WEIGHTS, REQUIRED_FORMATS
from verify_multi_format_scorecard_score_validation import passing_candidate
from verify_multi_format_scorecard_score_validation import validate


def sample_document() -> dict[str, Any]:
    candidates = {format_name: passing_candidate() for format_name in REQUIRED_FORMATS}
    return {
        "schema_version": 1,
        "acceptance": {
            "minimum_score": 80,
            "all_hard_gates_required": True,
            "threshold_relaxation_allowed": False,
        },
        "weights": dict(EXPECTED_WEIGHTS),
        "proposed_selection": {
            "approval_status": "approved",
            "profiles": {
                format_name: {"candidate": format_name, "profile": "test-profile"}
                for format_name in REQUIRED_FORMATS
            },
        },
        "candidates": candidates,
    }


def expect_invalid(document: dict[str, Any], expected_message: str, require_approved: bool = False) -> None:
    try:
        validate(document, require_approved=require_approved)
    except ValueError as error:
        if expected_message not in str(error):
            raise AssertionError(f"expected {expected_message!r}, got {error!r}") from error
        return
    raise AssertionError(f"expected invalid scorecard containing {expected_message!r}")
