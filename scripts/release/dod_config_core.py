"""Storybook acceptance DoD configuration."""
from __future__ import annotations

import pathlib
import re
ROOT = pathlib.Path(__file__).resolve().parents[2]
DOD_CONFIGURATION_SOURCES = (
    ROOT / "scripts/release/dod_config_core.py",
    ROOT / "scripts/release/dod_config_acceptance.py",
    ROOT / "scripts/release/dod_config_paths.py",
    ROOT / "scripts/release/dod_config_raster.py",
    ROOT / "scripts/release/dod_config_metrics.py",
    ROOT / "scripts/release/dod_config_geometry_a.py",
    ROOT / "scripts/release/dod_config_geometry_b.py",
    ROOT / "scripts/release/dod_config_reference.py",
    ROOT / "scripts/release/dod_config_live.py",
)
DOD_SUPPORT_MODULE_SOURCES = (
    ROOT / "scripts/release/dod_source_graph.py",
    ROOT / "scripts/release/dod_feedback_basics.py",
    ROOT / "scripts/release/dod_kuc_ledger.py",
    ROOT / "scripts/release/dod_kuc_registry.py",
    ROOT / "scripts/release/dod_ledger_contracts.py",
    ROOT / "scripts/release/dod_source_contracts.py",
    ROOT / "scripts/release/dod_runtime_contracts.py",
    ROOT / "scripts/release/dod_acceptance_fixture.py",
    ROOT / "scripts/release/dod_geometry_bands.py",
    ROOT / "scripts/release/dod_image_metrics.py",
    ROOT / "scripts/release/dod_reference_text_metrics.py",
    ROOT / "scripts/release/dod_reference_pair_metrics.py",
    ROOT / "scripts/release/dod_reference_content_metrics.py",
    ROOT / "scripts/release/dod_live_theme_metrics.py",
    ROOT / "scripts/release/dod_live_light_metrics.py",
    ROOT / "scripts/release/dod_live_interaction_metrics.py",
    ROOT / "scripts/release/dod_text_band_metrics.py",
    ROOT / "scripts/release/dod_margin_metrics.py",
    ROOT / "scripts/release/dod_table_section_metrics.py",
    ROOT / "scripts/release/dod_table_grid_metrics.py",
    ROOT / "scripts/release/dod_sidebar_metrics.py",
    ROOT / "scripts/release/dod_diagram_control_metrics.py",
    ROOT / "scripts/release/dod_html_center_metrics.py",
    ROOT / "scripts/release/dod_link_underline_metrics.py",
    ROOT / "scripts/release/dod_hover_highlight_metrics.py",
    ROOT / "scripts/release/dod_freshness_primitives.py",
    ROOT / "scripts/release/dod_selftest_acceptance_cases.py",
    ROOT / "scripts/release/dod_selftest_link_underline.py",
    ROOT / "scripts/release/dod_selftest_kuc_ledger.py",
    ROOT / "scripts/release/dod_selftest_kuc_dependencies.py",
    ROOT / "scripts/release/dod_selftest_manifest_freshness.py",
    ROOT / "scripts/release/dod_selftest_visual_reference.py",
    ROOT / "scripts/release/dod_selftest_link_metrics.py",
    ROOT / "scripts/release/dod_selftest_hover_metrics.py",
    ROOT / "scripts/release/dod_selftest_text_bands.py",
    ROOT / "scripts/release/dod_selftest_sidebar.py",
    ROOT / "scripts/release/dod_selftest_table_grid.py",
    ROOT / "scripts/release/dod_selftest_reference_live.py",
    ROOT / "scripts/release/dod_selftest_margin_table.py",
    ROOT / "scripts/release/dod_selftest_diagram_controls.py",
    ROOT / "scripts/release/dod_selftest_html_center.py",
    ROOT / "scripts/release/dod_selftest_acceptance_artifacts.py",
    ROOT / "scripts/release/dod_selftest_native_headless.py",
    ROOT / "scripts/release/dod_selftest_ci_runtime.py",
    ROOT / "scripts/release/dod_selftest_release_runtime.py",
    ROOT / "scripts/release/dod_selftest_handoff.py",
    ROOT / "scripts/release/dod_cli_runner.py",
    ROOT / "scripts/release/dod_source_tracking.py",
    ROOT / "scripts/release/dod_acceptance_document.py",
    ROOT / "scripts/release/dod_artifact_manifest.py",
    ROOT / "scripts/release/dod_artifact_dimensions.py",
    ROOT / "scripts/release/dod_artifact_content_validators.py",
    ROOT / "scripts/release/dod_artifact_raster.py",
    ROOT / "scripts/release/dod_artifact_crop.py",
    ROOT / "scripts/release/dod_artifact_freshness.py",
    ROOT / "scripts/release/dod_acceptance_contract_text.py",
    ROOT / "scripts/release/dod_selftest_runner.py",
    ROOT / "scripts/release/dod_artifact_gate.py",
    ROOT / "scripts/release/dod_storybook_gate.py",
)
LOCAL_CARGO_CONFIG = ROOT / ".cargo/config.toml"
CHANGE = (
    ROOT
    / "openspec/changes/archive/2026-09-28-v0-2-0-markdown-viewer-kuc-integration"
)
USER_FEEDBACK = CHANGE / "user-feedback-todo.md"
REMAINING_PLAN = CHANGE / "remaining-plan.md"
STORYBOOK_USER_ACCEPTANCE = CHANGE / "storybook-user-acceptance.md"
CI_WORKFLOW = ROOT / ".github/workflows/test-and-build.yml"
PREFLIGHT_WORKFLOW = ROOT / ".github/workflows/release-preflight.yml"
RELEASE_WORKFLOW = ROOT / ".github/workflows/release.yml"
HANDOFF_FEEDBACK_LEDGER_FILES = (
    ROOT / "handoff-kdv-v0.2.0-viewer-recovery-2026-06-13.md",
    ROOT / "handoff-kdv-v0.2.0-work-instruction-2026-06-13.md",
)
CANONICAL_FEEDBACK_LEDGER_RELATIVE_PATH = USER_FEEDBACK.relative_to(ROOT).as_posix()
CANONICAL_FEEDBACK_LEDGER_PATH = USER_FEEDBACK.as_posix()
STALE_ROOT_FEEDBACK_LEDGER_PATH = (ROOT / "user-feedback-todo.md").as_posix()

OPEN_CHECKLIST_RE = re.compile(r"^- \[ \] .+", re.MULTILINE)
ACCEPTANCE_STATUS_RE = re.compile(r"^\s*status\s*:\s*(?P<status>[a-zA-Z_-]+)\s*$")
CHECKLIST_ITEM_RE = re.compile(r"^- \[(?P<status>.)\]\s+(?P<label>.+?)\s*$", re.MULTILINE)
EVIDENCE_FIELD_RE = re.compile(r"^- (?P<field>confirmed_by|confirmed_at):\s*(?P<value>.+?)\s*$")
CONFIRMED_AT_RE = re.compile(
    r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:Z|[+-]\d{2}:\d{2})$"
)
CONFIRMED_BY_PLACEHOLDERS = {"", "human reviewer", "reviewer", "user", "tbd", "n/a", "none"}
REQUIRED_EVIDENCE_FIELDS = ("confirmed_by", "confirmed_at")
HUMAN_ACCEPTANCE_NOTE_RE = re.compile(r"^\s*-\s+human acceptance:\s*(?P<note>.+?)\s*$")
HUMAN_ACCEPTANCE_NOTE_REQUIRED_TOKENS = ("just storybook", "KatanA", "interactive")
HUMAN_ACCEPTANCE_NOTE_FORBIDDEN_MARKERS = (
    "pending",
    "not human acceptance",
    "代替ではない",
    "automated evidence only",
    "headless",
    "screenshot / score gate",
)
PENDING_ACCEPTANCE_REQUIRED_OPEN_FEEDBACK_IDS = ("UF-040", "UF-042")
KUC_ISSUE_7_URL = "https://github.com/HiroyukiFuruno/katana-ui-core/issues/7"
KUC_ISSUE_8_URL = "https://github.com/HiroyukiFuruno/katana-ui-core/issues/8"
KUC_CARGO_GIT_URL = "https://github.com/HiroyukiFuruno/katana-ui-core.git"
KUC_CARGO_TAG = "v0.1.4"
KUC_CARGO_VERSION = "0.1.4"
KUC_CARGO_REV = "554f13f2c219115cbd3a2c3dc3d02fd5306c4743"
KUC_CARGO_LOCK_SOURCE = (
    f"git+{KUC_CARGO_GIT_URL}?tag={KUC_CARGO_TAG}#{KUC_CARGO_REV}"
)
KUC_INTERACTION_TARGET_STALE_CARGO_TAG = "v0.1.1"
KUC_INTERACTION_TARGET_STALE_CARGO_REV = "50eef732edaf2b8b29f55e74827a4f3ac8693243"
KUC_INTERACTION_TARGET_STALE_CARGO_LOCK_SOURCE = (
    "git+https://github.com/HiroyukiFuruno/katana-ui-core.git"
    f"?tag={KUC_INTERACTION_TARGET_STALE_CARGO_TAG}"
    f"#{KUC_INTERACTION_TARGET_STALE_CARGO_REV}"
)
KUC_REGISTRY_VERSION = "0.8.3"
KUC_REGISTRY_SOURCE = "registry+https://github.com/rust-lang/crates.io-index"
KUC_CARGO_DEPENDENCY_NAMES = ("katana-ui-core",)
KUC_CARGO_FORBIDDEN_SIBLING_MARKERS = (
    "../katana-ui-core",
    "../../../../katana-ui-core",
)
KUC_CONTEXT_MENU_ADR = (
    CHANGE / "adrs/2026-06-23-kuc-installed-boundary-and-context-menu-actions.md"
)
KUC_INTERACTION_TARGET_ADR = (
    CHANGE / "adrs/2026-06-23-kuc-interaction-target-contract.md"
)
KUC_DOCUMENT_VIEWER_HARNESS_ADR = (
    CHANGE / "adrs/2026-06-24-document-viewer-harness-ownership.md"
)
KUC_INTERACTION_TARGET_REQUIRED_TOKENS = (
    "TreeView",
    "FileTree",
    "SettingsList",
    "Toggle",
    "Button",
    "link-like span",
    "media control",
    "typed action injection",
)
KUC_INTERACTION_TARGET_COMPLETION_REQUIRED_TOKENS = (
    "KUC #8 completion evidence:",
    KUC_ISSUE_8_URL,
    "TreeView / FileTree / SettingsList / Toggle / Button / link-like span / media control",
    "host_action_hits",
    "interaction_for_hit",
    "UiTreeInteractionTarget",
    "UiTreeSurfaceHost::interaction_target_for_hits_at",
    "cargo test -p katana-ui-core-storybook --locked ui_tree_interaction_surface",
    "cargo test -p katana-ui-core-storybook --locked ui_tree_storybook_host",
    "cargo test -p katana-ui-core --locked settings",
    "cargo test -p katana-ui-core --locked file_tree",
    "cargo test -p kdv-storybook --locked no_reintroduced_manual_storybook_action_contracts",
)
KUC_INTERACTION_TARGET_KDV_REQUIRED_TOKENS = (
    "UiTreeInteractionTarget",
    "interaction_target_for_hits_at",
    "hover_node_id",
)
KUC_DOCUMENT_VIEWER_REJECTED_COMMAND = (
    "cargo test -p katana-ui-core-storybook --locked document_viewer"
)
KDV_DOCUMENT_VIEWER_REQUIRED_COMMAND = (
    "cargo test -p kdv-storybook --locked document_viewer"
)
KUC_DOCUMENT_VIEWER_OWNERSHIP_REQUIRED_TOKENS = (
    "KDV owns the KatanA document_viewer harness",
    "katana-document-viewer",
    "katana-ui-core-storybook",
    "0 passed",
    "not release proof",
    KDV_DOCUMENT_VIEWER_REQUIRED_COMMAND,
    KUC_DOCUMENT_VIEWER_REJECTED_COMMAND,
)
