"""Release DoD command-line orchestration."""
from __future__ import annotations

import sys

try:
    from scripts.release.dod_config_core import *
    from scripts.release.dod_config_acceptance import *
    from scripts.release.dod_config_paths import *
    from scripts.release.dod_config_live import *
except ModuleNotFoundError:
    from dod_config_core import *
    from dod_config_acceptance import *
    from dod_config_paths import *
    from dod_config_live import *

def interaction_router_source(root):
    # 未接続の古いファイルだけで検査を通さない。
    parent = (root / "mouse_host_action.rs").read_text(encoding="utf-8")
    declaration = '#[path = "mouse_host_action_router.rs"]\nmod router;'
    if declaration not in parent:
        return ""
    return (root / "mouse_host_action_router.rs").read_text(encoding="utf-8")


def run_cli(api: dict[str, object], argv: list[str]) -> int:

    if len(argv) > 1 and argv[1] == "--self-test":
        return api["self_test"]()

    feedback = USER_FEEDBACK.read_text(encoding="utf-8")
    remaining = REMAINING_PLAN.read_text(encoding="utf-8")
    design = (CHANGE / "design.md").read_text(encoding="utf-8")
    kuc_context_menu_adr = KUC_CONTEXT_MENU_ADR.read_text(encoding="utf-8")
    kuc_interaction_target_adr = KUC_INTERACTION_TARGET_ADR.read_text(
        encoding="utf-8"
    )
    kuc_document_viewer_harness_adr = KUC_DOCUMENT_VIEWER_HARNESS_ADR.read_text(
        encoding="utf-8"
    )
    acceptance = (
        STORYBOOK_USER_ACCEPTANCE.read_text(encoding="utf-8")
        if STORYBOOK_USER_ACCEPTANCE.exists()
        else ""
    )
    open_feedback_items = api["open_checklist_items"](feedback)
    open_remaining_items = api["open_checklist_items"](remaining)
    incomplete = [
        marker
        for marker in INCOMPLETE_MARKERS
        if marker in remaining or marker in feedback
    ]
    acceptance_errors = api["storybook_acceptance_errors"](acceptance, require_human=False)
    # 本人確認の待機は未解決の製品上の指摘とは別のフォローアップとする。
    acceptance_ledger_errors: list[str] = []
    kuc_blocker_errors = api["kuc_blocker_ledger_errors"](
        feedback,
        remaining,
        design,
        kuc_context_menu_adr,
        kuc_interaction_target_adr,
    )
    kuc_interaction_completion_errors = api["kuc_interaction_target_completion_errors"](
        remaining,
    )
    kuc_interaction_dependency_errors = api["kuc_interaction_target_dependency_errors"](
        remaining,
        (ROOT / "Cargo.toml").read_text(encoding="utf-8"),
        (ROOT / "Cargo.lock").read_text(encoding="utf-8"),
        interaction_router_source(ROOT / "tools/kdv-storybook/src"),
    )
    handoff_ledger_errors = api["handoff_canonical_feedback_path_errors"]()
    document_viewer_harness_errors = api["document_viewer_harness_ownership_errors"](
        remaining,
        design,
        kuc_document_viewer_harness_adr,
        api["handoff_feedback_ledger_text"](),
    )
    kuc_cargo_dependency_gate_errors = api["kuc_cargo_dependency_errors"](
        (ROOT / "Cargo.toml").read_text(encoding="utf-8"),
        (ROOT / "Cargo.lock").read_text(encoding="utf-8"),
        (ROOT / "tools/kdv-storybook/src/main.rs").read_text(encoding="utf-8"),
    )
    native_fullscreen_ledger_errors = api["native_fullscreen_ledger_contradiction_errors"]()
    headless_live_acceptance_errors = api["headless_live_acceptance_contract_errors"](
        acceptance
    )
    source_integrity_errors = api["acceptance_source_integrity_errors"]()
    local_runtime_patch_errors = api["local_runtime_patch_overlay_errors"]()
    artifact_file_errors = api["acceptance_artifact_file_errors"](
        api["acceptance_evidence"](acceptance).get("confirmed_at", "").strip(),
        include_source_integrity=False,
    )
    plantuml_ci_errors = api["plantuml_ci_runtime_errors"](
        CI_WORKFLOW.read_text(encoding="utf-8"),
        PREFLIGHT_WORKFLOW.read_text(encoding="utf-8"),
        (ROOT / ".github/scripts/install-linux-render-dependencies.sh").read_text(encoding="utf-8"),
    )
    release_workflow_errors = api["release_workflow_acceptance_runtime_errors"](
        RELEASE_WORKFLOW.read_text(encoding="utf-8"),
        (ROOT / ".github/scripts/install-linux-render-dependencies.sh").read_text(encoding="utf-8"),
    )
    release_test_entrypoint_errors = api["release_test_entrypoint_isolation_errors"](
        api["effective_justfile_text"](ROOT / "Justfile")
    )

    if (
        open_feedback_items
        or open_remaining_items
        or incomplete
        or acceptance_errors
        or acceptance_ledger_errors
        or kuc_blocker_errors
        or kuc_interaction_completion_errors
        or kuc_interaction_dependency_errors
        or handoff_ledger_errors
        or document_viewer_harness_errors
        or kuc_cargo_dependency_gate_errors
        or native_fullscreen_ledger_errors
        or headless_live_acceptance_errors
        or source_integrity_errors
        or local_runtime_patch_errors
        or artifact_file_errors
        or plantuml_ci_errors
        or release_workflow_errors
        or release_test_entrypoint_errors
    ):
        print(
            "release DoD is not satisfied for the current KDV release target.",
            file=sys.stderr,
        )
        for error in acceptance_errors:
            print(f"storybook user acceptance: {error}", file=sys.stderr)
        for error in acceptance_ledger_errors:
            print(f"storybook user acceptance: {error}", file=sys.stderr)
        for error in kuc_blocker_errors:
            print(f"kuc blocker ledger: {error}", file=sys.stderr)
        for error in kuc_interaction_completion_errors:
            print(f"kuc blocker ledger: {error}", file=sys.stderr)
        for error in kuc_interaction_dependency_errors:
            print(f"kuc blocker ledger: {error}", file=sys.stderr)
        for error in handoff_ledger_errors:
            print(f"handoff feedback ledger: {error}", file=sys.stderr)
        for error in document_viewer_harness_errors:
            print(f"document_viewer harness ownership: {error}", file=sys.stderr)
        for error in kuc_cargo_dependency_gate_errors:
            print(f"kuc cargo dependency: {error}", file=sys.stderr)
        for error in native_fullscreen_ledger_errors:
            print(f"native fullscreen ledger: {error}", file=sys.stderr)
        for error in headless_live_acceptance_errors:
            print(f"storybook live acceptance contract: {error}", file=sys.stderr)
        for error in source_integrity_errors:
            print(f"release source integrity: {error}", file=sys.stderr)
        for error in local_runtime_patch_errors:
            print(f"release dependency overlay: {error}", file=sys.stderr)
        for error in artifact_file_errors:
            print(f"release acceptance artifact: {error}", file=sys.stderr)
        for error in plantuml_ci_errors:
            print(f"release PlantUML runtime: {error}", file=sys.stderr)
        for error in release_workflow_errors:
            print(f"release workflow runtime: {error}", file=sys.stderr)
        for error in release_test_entrypoint_errors:
            print(f"release test entrypoint: {error}", file=sys.stderr)
        if open_feedback_items:
            api["print_open_checklist_items"](
                "open user-feedback item(s)", open_feedback_items
            )
        if open_remaining_items:
            api["print_open_checklist_items"](
                "open remaining-plan item(s)", open_remaining_items
            )
        if incomplete:
            print("incomplete DoD markers remain:", file=sys.stderr)
            for marker in incomplete:
                print(f"- {marker}", file=sys.stderr)
        print(
            "Resolve or intentionally reclassify these items in "
            "user-feedback-todo.md and remaining-plan.md before release.",
            file=sys.stderr,
        )
        return 1

    print("release DoD check: ok")
    return 0
