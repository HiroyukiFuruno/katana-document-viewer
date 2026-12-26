from __future__ import annotations
from typing import Any
from verify_multi_format_scorecard_common import EXPECTED_WEIGHTS, RELEASE_DECISIONS, REQUIRED_FORMATS


def require_mapping(value: Any, field: str) -> dict[str, Any]:
    if not isinstance(value, dict):
        raise ValueError(f"{field} must be an object")
    return value


def validate_score(candidate_name: str, candidate: dict[str, Any], weights: dict[str, int]) -> None:
    score = candidate.get("score")
    if score is None:
        return
    score = require_mapping(score, f"candidate {candidate_name} score")
    expected_keys = set(weights) | {"total"}
    if set(score) != expected_keys:
        raise ValueError(f"candidate {candidate_name} score keys do not match fixed weights")

    calculated_total = 0
    for dimension, maximum in weights.items():
        value = score.get(dimension)
        if not isinstance(value, int) or isinstance(value, bool):
            raise ValueError(f"candidate {candidate_name} {dimension} score must be an integer")
        if value < 0 or value > maximum:
            raise ValueError(
                f"candidate {candidate_name} {dimension} score {value} is outside 0..{maximum}"
            )
        calculated_total += value

    if score.get("total") != calculated_total:
        raise ValueError(
            f"candidate {candidate_name} total {score.get('total')} does not equal {calculated_total}"
        )


def validate_decision(
    candidate_name: str,
    candidate: dict[str, Any],
    minimum_score: int,
) -> None:
    hard_gate = candidate.get("hard_gate")
    decision = candidate.get("decision")
    if not isinstance(hard_gate, str) or not hard_gate:
        raise ValueError(f"candidate {candidate_name} hard_gate is required")
    if not isinstance(decision, str) or not decision:
        raise ValueError(f"candidate {candidate_name} decision is required")

    score = candidate.get("score")
    total = score.get("total") if isinstance(score, dict) else None
    if decision in RELEASE_DECISIONS:
        if hard_gate != "pass":
            raise ValueError(
                f"release candidate {candidate_name} must pass every hard gate"
            )
        if not isinstance(total, int) or total < minimum_score:
            raise ValueError(
                f"release candidate {candidate_name} must score at least {minimum_score}"
            )
    if decision.startswith("recommended_after_"):
        if not hard_gate.startswith("conditional_"):
            raise ValueError(
                f"conditional recommendation {candidate_name} must have a conditional hard gate"
            )
        if not isinstance(total, int) or total < minimum_score:
            raise ValueError(
                f"conditional recommendation {candidate_name} must score at least {minimum_score}"
            )
    if decision.startswith("rejected") and hard_gate == "pass":
        raise ValueError(f"rejected candidate {candidate_name} cannot have passing hard gates")


def validate_selection(
    document: dict[str, Any],
    candidates: dict[str, Any],
    minimum_score: int,
    require_approved: bool,
) -> None:
    selection = require_mapping(document.get("proposed_selection"), "proposed_selection")
    status = selection.get("approval_status")
    if status not in {"pending", "approved"}:
        raise ValueError("proposed_selection approval_status must be pending or approved")
    if require_approved and status != "approved":
        raise ValueError("multi-format profile selection has not been explicitly approved")
    profiles = require_mapping(selection.get("profiles"), "proposed_selection profiles")
    if set(profiles) != REQUIRED_FORMATS:
        raise ValueError("proposed_selection must define exactly pdf, docx, xlsx, and pptx")

    for format_name, raw_profile in profiles.items():
        profile = require_mapping(raw_profile, f"proposed_selection profile {format_name}")
        candidate_name = profile.get("candidate")
        profile_name = profile.get("profile")
        if not isinstance(candidate_name, str) or candidate_name not in candidates:
            raise ValueError(f"selected {format_name} candidate does not exist: {candidate_name}")
        if not isinstance(profile_name, str) or not profile_name:
            raise ValueError(f"selected {format_name} profile name is required")

        if require_approved:
            candidate = require_mapping(candidates[candidate_name], f"candidate {candidate_name}")
            score = require_mapping(candidate.get("score"), f"candidate {candidate_name} score")
            if score.get("total", -1) < minimum_score:
                raise ValueError(
                    f"selected {format_name} candidate {candidate_name} is below {minimum_score}"
                )
            if candidate.get("hard_gate") != "pass":
                raise ValueError(
                    f"selected {format_name} candidate {candidate_name} has not passed every hard gate"
                )
            if candidate.get("decision") not in RELEASE_DECISIONS:
                raise ValueError(
                    f"selected {format_name} candidate {candidate_name} is not release-approved"
                )


def validate(document: dict[str, Any], require_approved: bool = False) -> None:
    if document.get("schema_version") != 1:
        raise ValueError("unsupported multi-format scorecard schema")

    acceptance = require_mapping(document.get("acceptance"), "acceptance")
    if acceptance != {
        "minimum_score": 80,
        "all_hard_gates_required": True,
        "threshold_relaxation_allowed": False,
    }:
        raise ValueError("multi-format acceptance contract was relaxed or changed")

    weights = require_mapping(document.get("weights"), "weights")
    if weights != EXPECTED_WEIGHTS or sum(weights.values()) != 100:
        raise ValueError("multi-format score weights must match the fixed 100-point rubric")

    candidates = require_mapping(document.get("candidates"), "candidates")
    if not candidates:
        raise ValueError("at least one multi-format candidate is required")
    minimum_score = acceptance["minimum_score"]
    for candidate_name, raw_candidate in candidates.items():
        candidate = require_mapping(raw_candidate, f"candidate {candidate_name}")
        validate_score(candidate_name, candidate, weights)
        validate_decision(candidate_name, candidate, minimum_score)

    validate_selection(document, candidates, minimum_score, require_approved)


def passing_candidate() -> dict[str, Any]:
    score = dict(EXPECTED_WEIGHTS)
    score["total"] = 100
    return {
        "score": score,
        "hard_gate": "pass",
        "decision": "recommended",
    }
