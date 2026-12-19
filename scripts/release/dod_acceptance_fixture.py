"""Synthetic acceptance documents used by the release DoD self-test."""
from __future__ import annotations

try:
    from scripts.release.dod_config_acceptance import *
except ModuleNotFoundError:
    from dod_config_acceptance import *

def acceptance_document(status: str, checked: bool, evidence: bool) -> str:
    marker = "x" if checked else " "
    checklist = "\n".join(
        f"- [{marker}] {required}" for required in REQUIRED_ACCEPTANCE_CHECKS
    )
    confirmed_by = "hiroyuki_furuno" if evidence else ""
    confirmed_at = "2026-06-18T00:00:00+09:00" if evidence else ""
    matrix = "\n".join(
        f"| {required} | {acceptance_matrix_evidence_text(required)} | human confirmed |"
        for required in REQUIRED_ACCEPTANCE_CHECKS
    )
    artifact_notes = "\n".join(
        f"- artifact: {required}" for required in REQUIRED_ACCEPTANCE_ARTIFACTS
    )
    human_acceptance_note = (
        "- human acceptance: hiroyuki_furuno confirmed KatanA parity by operating "
        "just storybook as an interactive viewer on the real machine."
        if evidence
        else ""
    )
    return f"""# Storybook User Acceptance

status: {status}

## Acceptance Checklist

{checklist}

## Evidence

- confirmed_by: {confirmed_by}
- confirmed_at: {confirmed_at}
{human_acceptance_note}
{artifact_notes}

## Automated Evidence Matrix

| Acceptance item | Automated evidence | Human acceptance status |
| --- | --- | --- |
{matrix}
"""



def acceptance_matrix_evidence_text(required: str) -> str:
    for check, tokens in REQUIRED_ACCEPTANCE_MATRIX_EVIDENCE_TOKENS:
        if check == required:
            return "; ".join(tokens)
    return "automated gate"
