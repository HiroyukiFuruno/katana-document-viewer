"""Self-tests for release workflow and registry publication contracts."""
from __future__ import annotations
import tempfile
from pathlib import Path
from toml_compat import loads as toml_loads
from release_contract_config import *
from release_contract_target import selected_engines
from release_contract_dependencies import multi_format_lockfile_errors
from release_contract_recipes import registry_consumer_contract_errors, staged_publish_errors
from release_contract_workflows import release_workflow_errors, v8_cache_refresh_errors

def self_test_workflows() -> None:
    sidebar_setup = (
        "sudo apt-get install -y strace",
        'KDV_SIDEBAR_FILE_TRACE="$RUNNER_TEMP/storybook-sidebar-files.trace" \\',
        'KDV_SIDEBAR_DIAGNOSTIC="$RUNNER_TEMP/storybook-sidebar-diagnostics.json" \\',
        'KDV_FOOTNOTE_FILE_TRACE="$RUNNER_TEMP/storybook-footnote-files.trace" \\',
        "xvfb-run -a just storybook-release-acceptance-artifacts",
    )
    release_preflight = "\n".join(
        (
            *sidebar_setup,
            'cp -a target/acceptance/preview-crop-reference/. "$RUNNER_TEMP/storybook-preview-crop-diagnostics/"',
            "cargo clean --profile dev",
            "cargo clean --profile release",
            "cargo clean --target-dir target/llvm-cov-target",
            'xvfb-run -a just VERSION="${{ steps.version.outputs.version }}" release-check',
            "name: Upload Storybook preview-crop diagnostics on failure",
            "if: failure()",
            "uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9",
            "path: target/acceptance/preview-crop-reference",
            "${{ runner.temp }}/storybook-preview-crop-diagnostics",
            "${{ runner.temp }}/storybook-sidebar-files.trace",
            "${{ runner.temp }}/storybook-sidebar-diagnostics.json",
            "${{ runner.temp }}/storybook-footnote-files.trace",
            "if-no-files-found: warn",
        )
    )
    release_workflow = "\n".join(
        (
            *sidebar_setup,
            'cp -a target/acceptance/preview-crop-reference/. "$RUNNER_TEMP/storybook-preview-crop-diagnostics/"',
            "cargo clean --profile dev",
            "cargo clean --profile release",
            "cargo clean --target-dir target/llvm-cov-target",
            "uses: taiki-e/install-action@cargo-semver-checks",
            "just release-dod-check",
            'xvfb-run -a just VERSION="${{ steps.version.outputs.version }}" release-verify',
            "name: Upload Storybook preview-crop diagnostics on failure",
            "if: failure()",
            "uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9",
            "path: target/acceptance/preview-crop-reference",
            "${{ runner.temp }}/storybook-preview-crop-diagnostics",
            "${{ runner.temp }}/storybook-sidebar-files.trace",
            "${{ runner.temp }}/storybook-sidebar-diagnostics.json",
            "${{ runner.temp }}/storybook-footnote-files.trace",
            "if-no-files-found: warn",
            "name: Create GitHub Release",
            "name: Publish crates.io",
            "name: Audit merged remote release branch",
            "GH_TOKEN: ${{ github.token }}",
            "post-release-cleanup.py --scope remote --branch \"${RELEASE_BRANCH}\"",
        )
    )
    assert not release_workflow_errors(release_preflight, release_workflow)
    assert release_workflow_errors(release_preflight, release_workflow + " --apply")
    assert release_workflow_errors(
        'xvfb-run -a just VERSION="${{ steps.version.outputs.version }}" release-check\n',
        release_workflow,
    )
    assert release_workflow_errors(
        "\n".join(reversed(release_preflight.splitlines())), release_workflow
    )
    assert release_workflow_errors(
        release_preflight,
        release_workflow.replace(
            "uses: taiki-e/install-action@cargo-semver-checks\n", ""
        ),
    )
    assert release_workflow_errors(
        release_preflight,
        release_workflow.replace("GH_TOKEN: ${{ github.token }}\n", "", 1),
    )
    for command in ("cargo clean --profile dev", "cargo clean --profile release"):
        assert release_workflow_errors(release_preflight.replace(command, "cargo clean"), release_workflow)
        assert release_workflow_errors(release_preflight, release_workflow.replace(command, ""))
    assert release_workflow_errors(release_preflight, release_workflow.replace("just release-dod-check", ""))
    unsafe = release_preflight.replace("cargo clean --profile dev", "cargo clean\ncargo clean --profile dev")
    assert release_workflow_errors(unsafe, release_workflow)
    assert release_workflow_errors(
        release_preflight,
        release_workflow.replace("cargo clean --target-dir target/llvm-cov-target\n", ""),
    )
    assert release_workflow_errors(
        release_preflight,
        release_workflow.replace(
            'cp -a target/acceptance/preview-crop-reference/. "$RUNNER_TEMP/storybook-preview-crop-diagnostics/"\n',
            "",
        ),
    )
    assert release_workflow_errors(
        release_preflight,
        release_workflow.replace(
            "${{ runner.temp }}/storybook-preview-crop-diagnostics\n", ""
        ),
    )
    for marker in (
        *sidebar_setup[:-1],
        "\\",
        "${{ runner.temp }}/storybook-sidebar-files.trace",
        "${{ runner.temp }}/storybook-sidebar-diagnostics.json",
        "${{ runner.temp }}/storybook-footnote-files.trace",
    ):
        assert release_workflow_errors(release_preflight, release_workflow.replace(marker, "", 1))
        assert release_workflow_errors(release_preflight.replace(marker, "", 1), release_workflow)
    v8_cache_workflow = "\n".join(
        (
            "uses: Swatinem/rust-cache@v2",
            "name: Refresh V8 link artifact after cache restore",
            "run: cargo clean\n",
        )
    )
    assert not v8_cache_refresh_errors(
        {
            "CI workflow": v8_cache_workflow,
            "release preflight": v8_cache_workflow,
            "release workflow": v8_cache_workflow,
        }
    )
    assert v8_cache_refresh_errors({"CI workflow": "uses: Swatinem/rust-cache@v2"})
    assert v8_cache_refresh_errors(
        {"CI workflow": v8_cache_workflow.replace("cargo clean\n", "cargo clean -p v8\n")}
    )

def self_test_publish_and_lock(workspace_manifest: str) -> None:
    staged_publish = "\n".join(
        (
            "cargo publish -p katana-document-viewer --locked",
            "wait_until_published katana-document-viewer",
            "verify-registry-consumer-link.py",
        )
    )
    assert not staged_publish_errors(staged_publish)
    assert staged_publish_errors("wait_until_published katana-document-viewer")
    assert staged_publish_errors(
        staged_publish + "\ncargo publish -p katana-document-viewer-kuc --locked"
    )
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        (root / "tools/kdv-v8-registry-consumer/src").mkdir(parents=True)
        (root / "scripts/release").mkdir(parents=True)
        (root / "tools/kdv-v8-registry-consumer/Cargo.toml").write_text(
            '[dependencies]\nkatana-document-viewer = "__KDV_VERSION__"\n',
            encoding="utf-8",
        )
        (root / "tools/kdv-v8-registry-consumer/src/main.rs").write_text(
            "KrrMathRenderEngine::render_display_svg", encoding="utf-8"
        )
        (root / "scripts/release/verify-registry-consumer-link.py").write_text(
            '"metadata"\n"build"\nimport verify_registry_consumer_link_checks\n',
            encoding="utf-8",
        )
        checks = root / "scripts/release/verify_registry_consumer_link_checks.py"
        checks.write_text(REGISTRY_SOURCE, encoding="utf-8")
        assert not registry_consumer_contract_errors(root)
        checks.write_text("invalid source", encoding="utf-8")
        assert registry_consumer_contract_errors(root)
        checks.write_text(
            REGISTRY_SOURCE,
            encoding="utf-8",
        )
        assert not registry_consumer_contract_errors(root)
        (root / "tools/kdv-v8-registry-consumer/Cargo.toml").write_text(
            '[dependencies]\nkatana-document-viewer = { path = "../kdv" }\n',
            encoding="utf-8",
        )
        assert registry_consumer_contract_errors(root)
    selected_lock = "version = 4\n\n" + "\n\n".join(
        (
            "[[package]]\n"
            f'name = "{name}"\nversion = "{version}"\n'
            f'source = "{REGISTRY_SOURCE}"\n'
            f'checksum = "{"0" * 64}"'
        )
        for name, version in {
            **{package: version for package, version in selected_engines(toml_loads(workspace_manifest).get("workspace", {}).get("dependencies", {})).values()},
            **LINUX_SANDBOX_DEPENDENCIES,
            **FIXED_ENGINE_TRANSITIVES,
            "katana-ui-core": KUC_VERSION,
        }.items()
    )
    assert not multi_format_lockfile_errors(workspace_manifest, selected_lock)
    assert multi_format_lockfile_errors(
        workspace_manifest,
        selected_lock.replace('name = "ironcalc_base"\nversion = "0.9.1"',
                              'name = "ironcalc_base"\nversion = "0.9.0"'),
    )
    assert multi_format_lockfile_errors(
        workspace_manifest, selected_lock.replace('version = "0.7.0"', 'version = "0.6.8"', 1)
    )
