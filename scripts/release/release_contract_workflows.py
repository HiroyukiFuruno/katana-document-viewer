"""Workflow and cache release contract checks."""
from __future__ import annotations
import re
from release_contract_config import *


def release_workflow_errors(preflight: str, release: str) -> list[str]:
    workflows = {
        "release preflight": (preflight, "release-check"),
        "release workflow": (release, "release-verify"),
    }
    errors: list[str] = []
    for label, (workflow, required_recipe) in workflows.items():
        artifact_command = "xvfb-run -a just storybook-release-acceptance-artifacts"
        recipe_command = (
            'xvfb-run -a just VERSION="${{ steps.version.outputs.version }}" '
            f"{required_recipe}"
        )
        if recipe_command not in workflow:
            errors.append(f"{label} must run the KDV {required_recipe} recipe.")
        if label == "release workflow":
            semver_install = re.search(
                r"uses: taiki-e/install-action@[a-f0-9]{40}[^\n]*\n\s*with:\s*\n\s*tool: cargo-semver-checks@\d+\.\d+\.\d+\s*$",
                workflow, re.MULTILINE,
            )
            semver_position = semver_install.start() if semver_install else -1
            recipe_position = workflow.find(recipe_command)
            if semver_position < 0 or semver_position > recipe_position:
                errors.append(
                    "release workflow must install cargo-semver-checks before release-verify."
                )
        artifact_position = workflow.find(artifact_command)
        recipe_position = workflow.find(recipe_command)
        if artifact_position < 0 or recipe_position < 0 or artifact_position > recipe_position:
            errors.append(
                f"{label} must refresh static and live Storybook acceptance artifacts "
                f"before the KDV {required_recipe} recipe."
            )
        preserve_position = workflow.find(
            'cp -a target/acceptance/preview-crop-reference/. '
            '"$RUNNER_TEMP/storybook-preview-crop-diagnostics/"',
            artifact_position,
        )
        clean_position = workflow.find("cargo clean --profile dev\n", artifact_position)
        release_clean_position = workflow.find("cargo clean --profile release\n", artifact_position)
        if re.search(r"^\s*cargo clean\s*$", workflow[artifact_position:recipe_position], re.MULTILINE):
            errors.append(f"{label} must retain acceptance artifacts until the release gate.")
        coverage_clean_position = workflow.find(
            "cargo clean --target-dir target/llvm-cov-target", artifact_position
        )
        if not (
            artifact_position
            < preserve_position
            < clean_position
            < release_clean_position
            < coverage_clean_position
            < recipe_position
        ):
            errors.append(
                f"{label} must preserve preview-crop diagnostics, then clear default "
                f"and coverage build outputs before {required_recipe}."
            )
        if label == "release workflow" and not (
            coverage_clean_position < workflow.find("just release-dod-check", artifact_position) < recipe_position
        ):
            errors.append("release workflow must validate the regenerated acceptance evidence.")
        diagnostic_position = workflow.find(
            "name: Upload Storybook preview-crop diagnostics on failure"
        )
        diagnostic = workflow[diagnostic_position:] if diagnostic_position >= 0 else ""
        diagnostic_required = (
            "if: failure()",
            "uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9",
            "path:",
            "target/acceptance/preview-crop-reference",
            "${{ runner.temp }}/storybook-preview-crop-diagnostics",
            "if-no-files-found: warn",
        )
        if diagnostic_position <= recipe_position or any(
            marker not in diagnostic for marker in diagnostic_required
        ):
            errors.append(
                f"{label} must upload preview-crop diagnostics after a failed release gate."
            )
        setup = workflow[:artifact_position]
        commands = re.sub(r"\\\n[ \t]*", "", setup + artifact_command).splitlines()
        trace_env = (
            'KDV_SIDEBAR_FILE_TRACE="$RUNNER_TEMP/storybook-sidebar-files.trace" '
            'KDV_SIDEBAR_DIAGNOSTIC="$RUNNER_TEMP/storybook-sidebar-diagnostics.json" '
            'KDV_FOOTNOTE_FILE_TRACE="$RUNNER_TEMP/storybook-footnote-files.trace"'
        )
        if (
            "sudo apt-get install -y strace" not in setup
            or not commands or commands[-1].strip() != f"{trace_env} {artifact_command}"
            or "${{ runner.temp }}/storybook-sidebar-files.trace" not in diagnostic
            or "${{ runner.temp }}/storybook-sidebar-diagnostics.json" not in diagnostic
            or "${{ runner.temp }}/storybook-footnote-files.trace" not in diagnostic
        ):
            errors.append(
                f"{label} must collect sidebar and footnote traces and sidebar diagnostics."
            )
    release_created = release.find("name: Create GitHub Release")
    cleanup = release.find("name: Audit merged remote release branch")
    publish = release.find("name: Publish crates.io")
    cleanup_block = release[cleanup:] if cleanup >= 0 else ""
    cleanup_required = (
        "GH_TOKEN: ${{ github.token }}",
        "post-release-cleanup.py",
        '--scope remote',
        '--branch "${RELEASE_BRANCH}"',
    )
    if (
        release_created < 0
        or cleanup < 0
        or publish < 0
        or not release_created < publish < cleanup
        or any(token not in cleanup_block for token in cleanup_required)
        or "--apply" in cleanup_block
    ):
        errors.append(
            "release workflow must publish crates.io after the GitHub Release before a non-destructive remote branch audit."
        )
    return errors


def v8_cache_refresh_errors(workflows: dict[str, str]) -> list[str]:
    errors: list[str] = []
    for label, workflow in workflows.items():
        cache = re.search(r"uses: Swatinem/rust-cache@[a-f0-9]{40}\s+# v2\.\d+\.\d+\s*$", workflow, re.MULTILINE)
        cache_position = cache.start() if cache else -1
        refresh_position = workflow.find(
            "name: Refresh V8 link artifact after cache restore"
        )
        clean_position = workflow.find("run: cargo clean\n")
        if (
            cache_position == -1
            or refresh_position == -1
            or clean_position == -1
            or not cache_position < refresh_position <= clean_position
        ):
            errors.append(
                f"{label} must refresh V8 link artifacts after restoring the Rust cache."
            )
    return errors


def kuc_guard_consistency_errors(recovery_scanner: str, boundary_check: str) -> list[str]:
    errors = []
    match = re.search(r'^KUC_REGISTRY_VERSION = "([0-9]+\.[0-9]+\.[0-9]+)"$', recovery_scanner, re.MULTILINE)
    if match is None or match.group(1) != KUC_VERSION:
        errors.append("recovery DoD KUC version must match the release contract")
    if 'python3 "$script_dir/kuc_consumer_graph.py" "$kuc_version"' not in boundary_check:
        errors.append("document boundary must check the registry graph at the declared KUC version")
    if any(token in boundary_check for token in (
        "manifest_path", "resolve_cargo_package_root", "kuc_core_source_root",
        "check_file_tree_facade_contract", "katana-ui-core/src", "pub mod raster_host",
    )):
        errors.append("document boundary must not depend on KUC implementation sources")
    return errors
