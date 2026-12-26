"""GitHub Actions の実行順、固定バージョン、証跡保存の契約を検証する。"""
from __future__ import annotations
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
            "uses: taiki-e/install-action@22bcfa50df7492e061fabef284e558f934ac863e\nwith:\n  tool: cargo-semver-checks@0.52.0",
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
            "tool: cargo-semver-checks@0.52.0\n", ""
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
            "uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3",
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
    assert v8_cache_refresh_errors({"CI workflow": v8_cache_workflow.replace("d1527c8f67ef9af357290475d4af4b0fab8f12e0", "v2")})
    assert v8_cache_refresh_errors(
        {"CI workflow": v8_cache_workflow.replace("cargo clean\n", "cargo clean -p v8\n")}
    )
