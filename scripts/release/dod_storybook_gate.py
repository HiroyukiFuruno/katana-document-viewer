"""Validate the acceptance document and inject artifact checking at the boundary."""
from __future__ import annotations

from collections.abc import Callable

try:
    from scripts.release.dod_acceptance_document import *
    from scripts.release.dod_config_acceptance import *
    from scripts.release.dod_config_core import ROOT, STORYBOOK_USER_ACCEPTANCE
    from scripts.release.dod_feedback_basics import acceptance_status
    from scripts.release.dod_freshness_primitives import confirmed_at_future_error
except ModuleNotFoundError:
    from dod_acceptance_document import *
    from dod_config_acceptance import *
    from dod_config_core import ROOT, STORYBOOK_USER_ACCEPTANCE
    from dod_feedback_basics import acceptance_status
    from dod_freshness_primitives import confirmed_at_future_error


def storybook_acceptance_errors(
    acceptance: str,
    *,
    verify_artifact_files: bool,
    require_human: bool,
    artifact_file_errors: Callable[[str], list[str]],
) -> list[str]:
    if not require_human:
        return artifact_file_errors("") if verify_artifact_files else []
    errors: list[str] = []
    if acceptance_status(acceptance) != "accepted":
        errors.append(
            f"{STORYBOOK_USER_ACCEPTANCE.relative_to(ROOT)} must contain "
            "`status: accepted` after user confirms `just storybook`."
        )
    checklist_items = acceptance_checklist_items(acceptance)
    if not checklist_items:
        errors.append("acceptance checklist has no checkable item.")
    incomplete = sum(status.lower() != "x" for status, _ in checklist_items)
    if incomplete:
        errors.append(f"acceptance checklist still has {incomplete} incomplete item(s).")
    missing = missing_acceptance_checks(checklist_items)
    if missing:
        errors.append(f"acceptance checklist missing required item(s): {', '.join(missing)}.")
    evidence = acceptance_evidence(acceptance)
    absent = [field for field in REQUIRED_EVIDENCE_FIELDS if not evidence.get(field, "").strip()]
    if absent:
        errors.append(f"acceptance evidence missing: {', '.join(absent)}.")
    confirmed_by = evidence.get("confirmed_by", "").strip()
    if confirmed_by.lower() in CONFIRMED_BY_PLACEHOLDERS:
        errors.append("acceptance evidence confirmed_by must name the human reviewer.")
    confirmed_at = evidence.get("confirmed_at", "").strip()
    if confirmed_at and not CONFIRMED_AT_RE.fullmatch(confirmed_at):
        errors.append("acceptance evidence confirmed_at must be an ISO-8601 timestamp with timezone.")
    future_error = confirmed_at_future_error(confirmed_at)
    if future_error:
        errors.append(future_error)
    errors.extend(human_acceptance_note_errors(acceptance))
    _append_matrix_errors(errors, acceptance)
    artifacts = missing_acceptance_artifacts(acceptance)
    if artifacts:
        errors.append("acceptance evidence missing required artifact(s): " + ", ".join(artifacts) + ".")
    if verify_artifact_files:
        errors.extend(artifact_file_errors(confirmed_at))
    return errors


def _append_matrix_errors(errors: list[str], acceptance: str) -> None:
    missing = missing_acceptance_matrix_rows(acceptance)
    if missing:
        errors.append("acceptance evidence matrix missing required row(s): " + ", ".join(missing) + ".")
    pending = pending_acceptance_matrix_rows(acceptance)
    if pending:
        errors.append("acceptance evidence matrix still has pending human confirmation row(s): " + ", ".join(pending) + ".")
    weak = weak_acceptance_matrix_rows(acceptance)
    if weak:
        errors.append("acceptance evidence matrix row(s) must include accepted or confirmed human status: " + ", ".join(weak) + ".")
    evidence = weak_acceptance_matrix_evidence_rows(acceptance)
    if evidence:
        errors.append("acceptance evidence matrix row(s) must include required automated evidence token(s): " + ", ".join(evidence) + ".")
