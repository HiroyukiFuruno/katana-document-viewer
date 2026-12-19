"""KUC dependency and ownership regression cases."""
from __future__ import annotations

try:
    from scripts.release.dod_config_core import *
    from scripts.release.dod_kuc_ledger import *
    from scripts.release.dod_kuc_registry import *
    from scripts.release.dod_source_contracts import local_runtime_patch_overlay_errors_from_toml
except ModuleNotFoundError:
    from dod_config_core import *
    from dod_kuc_ledger import *
    from dod_kuc_registry import *
    from dod_source_contracts import local_runtime_patch_overlay_errors_from_toml

def kuc_dependency_selftest_failures(context: dict[str, str]) -> list[str]:
    failures: list[str] = []
    kuc_blocker_remaining = context["remaining"]
    kuc_blocker_design = context["design"]
    document_viewer_harness_adr = context["harness_adr"]
    document_viewer_handoff = context["handoff"]
    closed_kuc_interaction_with_evidence = context["closed_with_evidence"]
    stale_interaction_toml = "\n".join(
        f'{name} = {{ git = "{KUC_CARGO_GIT_URL}", '
        f'tag = "{KUC_INTERACTION_TARGET_STALE_CARGO_TAG}" }}'
        for name in KUC_CARGO_DEPENDENCY_NAMES
    )
    stale_interaction_lock = "\n".join(
        (
            f'name = "{name}"\n'
            f'source = "{KUC_INTERACTION_TARGET_STALE_CARGO_LOCK_SOURCE}"'
        )
        for name in KUC_CARGO_DEPENDENCY_NAMES
    )
    updated_interaction_toml = stale_interaction_toml.replace(
        KUC_INTERACTION_TARGET_STALE_CARGO_TAG,
        "v0.1.4",
    )
    updated_interaction_lock = stale_interaction_lock.replace(
        KUC_INTERACTION_TARGET_STALE_CARGO_LOCK_SOURCE,
        "git+https://github.com/HiroyukiFuruno/katana-ui-core.git"
        "?tag=v0.1.4#0123456789abcdef",
    )
    updated_mouse_host_action = (
        "use katana_ui_core_storybook::UiTreeInteractionTarget;\n"
        "UiTreeSurfaceHost::interaction_target_for_hits_at(&hits, &node_hits, x, y)\n"
        ".map(|target: UiTreeInteractionTarget| target.hover_node_id())\n"
    )
    if kuc_interaction_target_dependency_errors(
        kuc_blocker_remaining,
        stale_interaction_toml,
        stale_interaction_lock,
        "",
    ):
        failures.append("KUC #8 dependency scanner must allow open 追補26 blocker")
    if not kuc_interaction_target_dependency_errors(
        closed_kuc_interaction_with_evidence,
        stale_interaction_toml,
        stale_interaction_lock,
        "",
    ):
        failures.append(
            "KUC #8 dependency scanner must reject closed 追補26 on v0.1.1"
        )
    if kuc_interaction_target_dependency_errors(
        closed_kuc_interaction_with_evidence,
        updated_interaction_toml,
        updated_interaction_lock,
        updated_mouse_host_action,
    ):
        failures.append(
            "KUC #8 dependency scanner must allow closed 追補26 after KDV consumes "
            "the interaction target API"
        )
    if document_viewer_harness_ownership_errors(
        kuc_blocker_remaining,
        kuc_blocker_design + f" {KDV_DOCUMENT_VIEWER_REQUIRED_COMMAND}",
        document_viewer_harness_adr,
        document_viewer_handoff,
    ):
        failures.append("document_viewer harness scanner must allow current mapping")
    if not document_viewer_harness_ownership_errors(
        kuc_blocker_remaining,
        kuc_blocker_design + f" {KDV_DOCUMENT_VIEWER_REQUIRED_COMMAND}",
        document_viewer_harness_adr.replace(KDV_DOCUMENT_VIEWER_REQUIRED_COMMAND, ""),
        document_viewer_handoff,
    ):
        failures.append("document_viewer harness scanner must reject missing KDV command")
    if not document_viewer_harness_ownership_errors(
        kuc_blocker_remaining,
        kuc_blocker_design + f" {KDV_DOCUMENT_VIEWER_REQUIRED_COMMAND}",
        document_viewer_harness_adr,
        document_viewer_handoff
        + f"{KUC_DOCUMENT_VIEWER_REJECTED_COMMAND} -- --test-threads=1\n",
    ):
        failures.append(
            "document_viewer harness scanner must reject stale KUC document_viewer command"
        )
    valid_kuc_cargo_toml = (
        f'katana-ui-core = {{ version = "={KUC_REGISTRY_VERSION}", features = ["raster-host"] }}'
    )
    valid_kuc_cargo_lock = (
        "[[package]]\n"
        'name = "katana-ui-core"\n'
        f'version = "{KUC_REGISTRY_VERSION}"\n'
        'source = "registry+https://github.com/rust-lang/crates.io-index"'
    )
    if kuc_cargo_dependency_errors(
        valid_kuc_cargo_toml,
        valid_kuc_cargo_lock,
        "mod document_viewer;\nmod test_assert;\n",
    ):
        failures.append(f"KUC Cargo dependency scanner must allow exact registry v{KUC_REGISTRY_VERSION} deps")
    if not kuc_cargo_dependency_errors(
        valid_kuc_cargo_toml.replace(f'version = "={KUC_REGISTRY_VERSION}"', 'version = "=0.3.17"'),
        valid_kuc_cargo_lock,
        "mod document_viewer;\n",
    ):
        failures.append("KUC Cargo dependency scanner must reject stale Cargo.toml version")
    if not kuc_cargo_dependency_errors(
        valid_kuc_cargo_toml,
        valid_kuc_cargo_lock.replace(f'version = "{KUC_REGISTRY_VERSION}"', 'version = "0.3.17"'),
        "mod document_viewer;\n",
    ):
        failures.append("KUC Cargo dependency scanner must reject stale Cargo.lock version")
    if not kuc_cargo_dependency_errors(
        valid_kuc_cargo_toml.replace(
            f'version = "={KUC_REGISTRY_VERSION}", features',
            f'git = "https://github.com/HiroyukiFuruno/katana-ui-core.git", version = "={KUC_REGISTRY_VERSION}", features',
        ),
        valid_kuc_cargo_lock,
        "mod document_viewer;\n",
    ):
        failures.append("KUC Cargo dependency scanner must reject a KUC git override")
    if not kuc_cargo_dependency_errors(
        valid_kuc_cargo_toml
        + f'\nkatana-ui-core-storybook = {{ package = "katana-ui-core", version = "={KUC_REGISTRY_VERSION}", features = ["raster-host"] }}',
        valid_kuc_cargo_lock,
        "mod document_viewer;\n",
    ):
        failures.append("KUC Cargo dependency scanner must reject a second Storybook alias")
    if not kuc_cargo_dependency_errors(
        valid_kuc_cargo_toml,
        valid_kuc_cargo_lock,
        '#[path = "../../../../katana-ui-core/crates/katana-ui-core-storybook/src/document_viewer.rs"]\nmod document_viewer;\n',
    ):
        failures.append("KUC Cargo dependency scanner must reject sibling source include")
    local_runtime_patch = """[patch.crates-io]
katana-render-runtime = { path = "/tmp/katana-render-runtime" }
"""
    if not local_runtime_patch_overlay_errors_from_toml(local_runtime_patch):
        failures.append("local runtime patch scanner must reject a path overlay")
    if local_runtime_patch_overlay_errors_from_toml(""):
        failures.append("local runtime patch scanner must allow an absent overlay")
    return failures
