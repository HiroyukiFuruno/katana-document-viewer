"""KUC blocker ledger and completion regression cases."""
from __future__ import annotations

try:
    from scripts.release.dod_config_core import *
    from scripts.release.dod_feedback_basics import open_checklist_items
    from scripts.release.dod_kuc_ledger import *
except ModuleNotFoundError:
    from dod_config_core import *
    from dod_feedback_basics import open_checklist_items
    from dod_kuc_ledger import *

def kuc_ledger_selftest_failures(pending: str, accepted_complete: str) -> tuple[list[str], dict[str, str]]:
    failures: list[str] = []
    checklist = "- [ ] open release blocker\n- [/] partial item\n- [x] done item\n"
    if open_checklist_items(checklist) != ["- [ ] open release blocker"]:
        failures.append("open checklist scanner must only return unchecked items")
    pending_feedback = (
        "- [ ] UF-040: pending\n"
        "- [ ] UF-042: pending\n"
    )
    closed_feedback = (
        "- [x] UF-040: closed too early\n"
        "- [/] UF-042: partial only\n"
    )
    if pending_acceptance_required_open_feedback_errors(pending, pending_feedback):
        failures.append(
            "pending acceptance ledger scanner must allow open UF-040/UF-042"
        )
    if not pending_acceptance_required_open_feedback_errors(pending, closed_feedback):
        failures.append(
            "pending acceptance ledger scanner must reject closed UF-040/UF-042"
        )
    if pending_acceptance_required_open_feedback_errors(
        accepted_complete,
        closed_feedback,
    ):
        failures.append(
            "accepted acceptance ledger scanner must not require open UF-040/UF-042"
        )
    kuc_blocker_feedback = (
        pending_feedback
        + "- [ ] UF-043: pending context menu blocker\n"
        + f"- note: {KUC_ISSUE_7_URL}\n"
        + f"- note: {KUC_ISSUE_8_URL}\n"
    )
    kuc_blocker_remaining = (
        "- [ ] 2026-06-23 追補23: KUC ContextMenu blocker\n"
        f"  - KUC issue: {KUC_ISSUE_7_URL}\n"
        "- [ ] 2026-06-23 追補26: KUC interaction target blocker\n"
        f"  - KUC issue: {KUC_ISSUE_8_URL}\n"
        "- [/] 2026-06-23 追補30: document_viewer harness ownership\n"
        f"  - KDV command: {KDV_DOCUMENT_VIEWER_REQUIRED_COMMAND}\n"
    )
    kuc_blocker_design = (
        f"KUC issue #8 {KUC_ISSUE_8_URL} "
        + " ".join(KUC_INTERACTION_TARGET_REQUIRED_TOKENS)
    )
    kuc_blocker_adr = f"KUC issue #7 {KUC_ISSUE_7_URL}"
    kuc_interaction_adr = (
        f"KUC issue #8 {KUC_ISSUE_8_URL} "
        + " ".join(KUC_INTERACTION_TARGET_REQUIRED_TOKENS)
    )
    document_viewer_harness_adr = (
        "KDV owns the KatanA document_viewer harness. "
        "katana-document-viewer uses katana-ui-core-storybook as generic KUC "
        "component support. "
        f"`{KDV_DOCUMENT_VIEWER_REQUIRED_COMMAND}` is required. "
        f"`{KUC_DOCUMENT_VIEWER_REJECTED_COMMAND}` returned 0 passed and is "
        "not release proof."
    )
    document_viewer_handoff = (
        "KDV:\n"
        f"{KDV_DOCUMENT_VIEWER_REQUIRED_COMMAND} -- --test-threads=1\n"
        "KUC:\n"
        "cargo test -p katana-ui-core --locked settings -- --test-threads=1\n"
    )
    if kuc_blocker_ledger_errors(
        kuc_blocker_feedback,
        kuc_blocker_remaining,
        kuc_blocker_design,
        kuc_blocker_adr,
        kuc_interaction_adr,
    ):
        failures.append("KUC blocker ledger scanner must allow current blocker mapping")
    if not kuc_blocker_ledger_errors(
        kuc_blocker_feedback.replace("- [ ] UF-043", "- [/] UF-043"),
        kuc_blocker_remaining,
        kuc_blocker_design,
        kuc_blocker_adr,
        kuc_interaction_adr,
    ):
        failures.append("KUC blocker ledger scanner must reject closed UF-043")
    if not kuc_blocker_ledger_errors(
        kuc_blocker_feedback,
        kuc_blocker_remaining.replace(KUC_ISSUE_8_URL, ""),
        kuc_blocker_design,
        kuc_blocker_adr,
        kuc_interaction_adr,
    ):
        failures.append("KUC blocker ledger scanner must reject missing KUC #8 issue")
    if not kuc_blocker_ledger_errors(
        kuc_blocker_feedback,
        kuc_blocker_remaining,
        kuc_blocker_design.replace("typed action injection", ""),
        kuc_blocker_adr,
        kuc_interaction_adr,
    ):
        failures.append("KUC blocker ledger scanner must reject missing KUC #8 scope")
    if not kuc_blocker_ledger_errors(
        kuc_blocker_feedback,
        kuc_blocker_remaining,
        kuc_blocker_design,
        kuc_blocker_adr,
        kuc_interaction_adr.replace(KUC_ISSUE_8_URL, ""),
    ):
        failures.append("KUC blocker ledger scanner must reject missing KUC #8 ADR")
    if kuc_interaction_target_completion_errors(kuc_blocker_remaining):
        failures.append("KUC #8 completion scanner must allow open 追補26 blocker")
    closed_kuc_interaction_without_evidence = kuc_blocker_remaining.replace(
        "- [ ] 2026-06-23 追補26",
        "- [/] 2026-06-23 追補26",
    )
    if not kuc_interaction_target_completion_errors(
        closed_kuc_interaction_without_evidence
    ):
        failures.append(
            "KUC #8 completion scanner must reject closed 追補26 without evidence"
        )
    closed_kuc_interaction_with_evidence = (
        closed_kuc_interaction_without_evidence
        + "\nKUC #8 completion evidence:\n"
        + f"- issue: {KUC_ISSUE_8_URL}\n"
        + "- scope: TreeView / FileTree / SettingsList / Toggle / Button / "
        "link-like span / media control\n"
        + "- bridge: host_action_hits and interaction_for_hit\n"
        + "- API: UiTreeInteractionTarget and "
        "UiTreeSurfaceHost::interaction_target_for_hits_at\n"
        + "- KUC: cargo test -p katana-ui-core-storybook --locked "
        "ui_tree_interaction_surface\n"
        + "- KUC: cargo test -p katana-ui-core-storybook --locked "
        "ui_tree_storybook_host\n"
        + "- KUC: cargo test -p katana-ui-core --locked settings\n"
        + "- KUC: cargo test -p katana-ui-core --locked file_tree\n"
        + "- KDV: cargo test -p kdv-storybook --locked "
        "no_reintroduced_manual_storybook_action_contracts\n"
    )
    if kuc_interaction_target_completion_errors(closed_kuc_interaction_with_evidence):
        failures.append(
            "KUC #8 completion scanner must allow closed 追補26 with evidence"
        )
    return failures, {
        "remaining": kuc_blocker_remaining,
        "design": kuc_blocker_design,
        "harness_adr": document_viewer_harness_adr,
        "handoff": document_viewer_handoff,
        "closed_with_evidence": closed_kuc_interaction_with_evidence,
    }
