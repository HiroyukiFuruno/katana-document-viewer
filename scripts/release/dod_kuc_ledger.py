"""KUC blocker and ownership DoD checks."""
from __future__ import annotations

try:
    from scripts.release.dod_config_core import *
    from scripts.release.dod_config_acceptance import *
    from scripts.release.dod_feedback_basics import acceptance_status, open_checklist_items, open_feedback_item_ids
except ModuleNotFoundError:
    from dod_config_core import *
    from dod_config_acceptance import *
    from dod_feedback_basics import acceptance_status, open_checklist_items, open_feedback_item_ids

def pending_acceptance_required_open_feedback_errors(
    acceptance: str, feedback: str
) -> list[str]:
    if acceptance_status(acceptance) == "accepted":
        return []
    open_ids = open_feedback_item_ids(feedback)
    missing_ids = [
        feedback_id
        for feedback_id in PENDING_ACCEPTANCE_REQUIRED_OPEN_FEEDBACK_IDS
        if feedback_id not in open_ids
    ]
    if not missing_ids:
        return []
    return [
        "pending storybook acceptance must keep these user-feedback items open: "
        + ", ".join(missing_ids)
        + "."
    ]


def kuc_blocker_ledger_errors(
    feedback: str,
    remaining: str,
    design: str,
    kuc_context_menu_adr: str,
    kuc_interaction_target_adr: str,
) -> list[str]:
    errors: list[str] = []
    open_ids = open_feedback_item_ids(feedback)
    open_remaining = open_checklist_items(remaining)
    context_menu_blocker_open = any("追補23" in item for item in open_remaining)
    interaction_blocker_open = any("追補26" in item for item in open_remaining)

    if context_menu_blocker_open and "UF-043" not in open_ids:
        errors.append(
            "KUC #7 ContextMenu blocker is open, so UF-043 must remain open."
        )
    for label, text in (
        ("remaining-plan.md", remaining),
        ("user-feedback-todo.md", feedback),
        ("ContextMenu ADR", kuc_context_menu_adr),
    ):
        if KUC_ISSUE_7_URL not in text:
            errors.append(f"{label} must reference KUC issue #7: {KUC_ISSUE_7_URL}.")
    if interaction_blocker_open:
        for label, text in (
            ("remaining-plan.md", remaining),
            ("user-feedback-todo.md", feedback),
            ("design.md", design),
            ("InteractionTarget ADR", kuc_interaction_target_adr),
        ):
            if KUC_ISSUE_8_URL not in text:
                errors.append(
                    f"{label} must reference KUC issue #8: {KUC_ISSUE_8_URL}."
                )
        for label, text in (
            ("design.md", design),
            ("InteractionTarget ADR", kuc_interaction_target_adr),
        ):
            missing_tokens = [
                token
                for token in KUC_INTERACTION_TARGET_REQUIRED_TOKENS
                if token not in text
            ]
            if missing_tokens:
                errors.append(
                    f"{label} must keep KUC #8 interaction target scope tokens: "
                    + ", ".join(missing_tokens)
                    + "."
                )

    return errors


def kuc_interaction_target_completion_errors(remaining: str) -> list[str]:
    open_remaining = open_checklist_items(remaining)
    if any("追補26" in item for item in open_remaining):
        return []
    if "追補26" not in remaining:
        return [
            "remaining-plan.md must keep 追補26 open or document KUC #8 completion evidence."
        ]
    missing_tokens = [
        token
        for token in KUC_INTERACTION_TARGET_COMPLETION_REQUIRED_TOKENS
        if token not in remaining
    ]
    if not missing_tokens:
        return []
    return [
        "closed 追補26 must include KUC #8 completion evidence tokens: "
        + ", ".join(missing_tokens)
        + "."
    ]


def kuc_interaction_target_dependency_errors(
    remaining: str,
    cargo_toml: str,
    cargo_lock: str,
    mouse_host_action_rs: str,
) -> list[str]:
    open_remaining = open_checklist_items(remaining)
    if any("追補26" in item for item in open_remaining):
        return []
    if "追補26" not in remaining:
        return []

    errors: list[str] = []
    stale_dependency = (
        f'tag = "{KUC_INTERACTION_TARGET_STALE_CARGO_TAG}"'
    )
    if stale_dependency in cargo_toml:
        errors.append(
            "closed 追補26 must update KUC Cargo dependency beyond "
            f"{KUC_INTERACTION_TARGET_STALE_CARGO_TAG}; Cargo.toml still "
            f"contains {stale_dependency}."
        )
    if KUC_INTERACTION_TARGET_STALE_CARGO_LOCK_SOURCE in cargo_lock:
        errors.append(
            "closed 追補26 must update Cargo.lock to a KUC revision that "
            "contains UiTreeInteractionTarget."
        )
    missing_tokens = [
        token
        for token in KUC_INTERACTION_TARGET_KDV_REQUIRED_TOKENS
        if token not in mouse_host_action_rs
    ]
    if missing_tokens:
        errors.append(
            "closed 追補26 must make KDV consume KUC interaction target API in "
            "tools/kdv-storybook/src/mouse_host_action_router.rs: "
            + ", ".join(missing_tokens)
            + "."
        )
    return errors


def document_viewer_harness_ownership_errors(
    remaining: str,
    design: str,
    kuc_document_viewer_harness_adr: str,
    handoff_text: str,
) -> list[str]:
    errors: list[str] = []
    if "追補30" not in remaining:
        errors.append("remaining-plan.md must document the 追補30 ownership decision.")
    for token in KUC_DOCUMENT_VIEWER_OWNERSHIP_REQUIRED_TOKENS:
        if token not in kuc_document_viewer_harness_adr:
            errors.append(
                "DocumentViewer harness ADR must keep ownership token: "
                f"{token}."
            )
    if KDV_DOCUMENT_VIEWER_REQUIRED_COMMAND not in design:
        errors.append(
            "design.md must name the KDV document_viewer regression command: "
            f"{KDV_DOCUMENT_VIEWER_REQUIRED_COMMAND}."
        )
    if KDV_DOCUMENT_VIEWER_REQUIRED_COMMAND not in remaining:
        errors.append(
            "remaining-plan.md must name the KDV document_viewer regression command: "
            f"{KDV_DOCUMENT_VIEWER_REQUIRED_COMMAND}."
        )
    if KDV_DOCUMENT_VIEWER_REQUIRED_COMMAND not in handoff_text:
        errors.append(
            "handoff instructions must include the KDV document_viewer regression command: "
            f"{KDV_DOCUMENT_VIEWER_REQUIRED_COMMAND}."
        )
    if KUC_DOCUMENT_VIEWER_REJECTED_COMMAND in handoff_text:
        errors.append(
            "handoff instructions must not require the KUC Storybook document_viewer "
            f"filter command because it is not release proof: "
            f"{KUC_DOCUMENT_VIEWER_REJECTED_COMMAND}."
        )
    return errors
