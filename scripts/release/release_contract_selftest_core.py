"""Self-tests for target, manifest, and lockfile release contracts."""
from __future__ import annotations
import json
import re
import tempfile
from pathlib import Path
from toml_compat import loads as toml_loads
from justfile_source import effective_justfile_text
from release_contract_config import *
from release_contract_target import lockfile_errors, manifest_errors, release_contract, selected_engines
from release_contract_dependencies import multi_format_lockfile_errors, multi_format_manifest_errors
from release_contract_sources import office_baseline_contract_errors, office_baseline_source
from release_contract_recipes import justfile_errors
from release_contract_workflows import kuc_guard_consistency_errors


def self_test_foundation() -> None:
    boundary = 'python3 "$script_dir/kuc_consumer_graph.py" "$kuc_version"'
    scanner = f'KUC_REGISTRY_VERSION = "{KUC_VERSION}"'
    assert not kuc_guard_consistency_errors(scanner, boundary)
    assert kuc_guard_consistency_errors('KUC_REGISTRY_VERSION = "0.7.8"', boundary)
    assert kuc_guard_consistency_errors(scanner, boundary.replace('"$kuc_version"', '0.7.8'))
    assert kuc_guard_consistency_errors(scanner, boundary + '\nroot = package["manifest_path"]')
    repository = Path(__file__).resolve().parents[2]
    justfile = effective_justfile_text(repository / "Justfile")
    assert not justfile_errors(justfile), "normal checks must validate the release source contract first"
    assert justfile_errors(justfile + '\n    cd "{{KUC_ROOT}}" && cargo test\n')
    assert justfile_errors(justfile + '\n    cargo test --locked -p katana-ui-core-storybook\n')
    assert justfile_errors(justfile.replace("_check: release-contract-source-check fmt-check", "_check: fmt-check"))
    assert justfile_errors(justfile.replace("KDV_RELEASE_VERIFICATION=1 just check", "just check"))
    assert justfile_errors(justfile.replace("KDV_RELEASE_VERIFICATION=1 just check", ""))
    assert justfile_errors(justfile.replace("{{CARGO}} clean --profile dev", "{{CARGO}} clean"))
    baseline = office_baseline_source(repository)
    assert not office_baseline_contract_errors(baseline)
    assert office_baseline_contract_errors(baseline.replace("(19.0..=24.0)", "(18.0..=24.0)"))
    assert office_baseline_contract_errors(baseline.replace("paragraph_spacing_gate_rejects_compressed_actual_worker_pdf", "removed_negative_regression"))
    assert office_baseline_contract_errors(re.sub(r"assert!\(\s*preserves_paragraph_spacing\(&baselines\)", "assert!(true", baseline))
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        tests = root / "crates/katana-document-viewer/tests"
        (tests / "support").mkdir(parents=True)
        (tests / "support/office_wrapped_title_probe.rs").write_text(baseline, encoding="utf-8")
        (tests / "office_wrapped_title_contract.rs").write_text("", encoding="utf-8")
        try:
            office_baseline_source(root)
        except ValueError as error:
            assert "must declare probe" in str(error)
        else:
            raise AssertionError("an unreferenced probe must not satisfy the Office contract")
        (root / "openspec").mkdir()
        (root / "openspec/release-targets.json").write_text(
            json.dumps(
                {
                    "schema_version": "kdv.release-targets.v1",
                    "current": {
                        "minor_line": "0.4",
                        "change": "adapter",
                        "release_contract": RELEASE_CONTRACT,
                    },
                    "deferred": [],
                }
            ),
            encoding="utf-8",
        )
        assert release_contract(root, "v0.4.0") == RELEASE_CONTRACT
        try:
            release_contract(root, "v0.5.0")
        except ValueError:
            pass
        else:
            raise AssertionError("release contract must reject another release line")
    valid_manifest = (
        "[workspace.dependencies]\n"
        f'katana-render-runtime = "{KRR_DECLARED_VERSION}"\n'
    )
    assert not manifest_errors(valid_manifest)
    assert not manifest_errors(
        "[workspace.dependencies]\n"
        f'katana-render-runtime = {{ version = "{KRR_DECLARED_VERSION}" }}\n'
    )
    assert manifest_errors(valid_manifest + 'v8 = "152.2.0"\n')
    assert manifest_errors(
        '[workspace.dependencies]\nkatana-render-runtime = { path = "../krr" }\n'
    )


def self_test_multi_format() -> str:
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        (root / "crates/katana-document-viewer").mkdir(parents=True)
        selected_dependencies = "\n".join(
            (
                'hayro = "=0.10.0"',
                'office2pdf = { package = "office2pdf", version = "=0.7.0" }',
                'ironcalc = "=0.9.1"',
                'libc = "=0.2.192"',
                'seccompiler = "=0.5.0"',
                'skarn-sandbox = "=1.0.1"',
                f'katana-ui-core = {{ version = "{KUC_DECLARED_VERSION}", features = ["raster-host"] }}',
            )
        )
        workspace_manifest_path = root / "Cargo.toml"
        core_manifest_path = root / "crates/katana-document-viewer/Cargo.toml"
        workspace_manifest_path.write_text(
            f"[workspace]\nmembers = []\n[workspace.dependencies]\n{selected_dependencies}\n",
            encoding="utf-8",
        )
        core_manifest_path.write_text(
            '[package]\nname = "test"\nversion = "0.0.0"\n'
            f'[dependencies]\nkatana-ui-core = "{KUC_DECLARED_VERSION}"\n',
            encoding="utf-8",
        )
        assert not multi_format_manifest_errors(root, "v0.5.2")
        workspace_manifest = workspace_manifest_path.read_text(encoding="utf-8")
        core_manifest = core_manifest_path.read_text(encoding="utf-8")
        workspace_manifest_path.write_text(
            workspace_manifest.replace(KUC_DECLARED_VERSION, KUC_VERSION, 1),
            encoding="utf-8",
        )
        assert multi_format_manifest_errors(root, "v0.5.2")
        workspace_manifest_path.write_text(workspace_manifest, encoding="utf-8")
        core_manifest_path.write_text(
            core_manifest.replace(KUC_DECLARED_VERSION, KUC_VERSION, 1),
            encoding="utf-8",
        )
        assert multi_format_manifest_errors(root, "v0.5.2")
        core_manifest_path.write_text(core_manifest, encoding="utf-8")
        stale_manifest = workspace_manifest.replace(
            'office2pdf = { package = "office2pdf", version = "=0.7.0" }',
            'office2pdf = { package = "office2pdf", version = "0.7.0" }',
        )
        workspace_manifest_path.write_text(stale_manifest, encoding="utf-8")
        assert multi_format_manifest_errors(root, "v0.5.2")
    registry_lock = f"""
version = 4

[[package]]
name = "katana-render-runtime"
version = "{KRR_DECLARED_VERSION}"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "0000000000000000000000000000000000000000000000000000000000000000"

"""
    assert not lockfile_errors(registry_lock)
    declared_krr = f'version = "{KRR_DECLARED_VERSION}"'
    assert lockfile_errors(registry_lock.replace(declared_krr, 'version = "0.4.22"'))
    assert lockfile_errors(registry_lock.replace(declared_krr, 'version = "0.4.24"'))
    assert not lockfile_errors(registry_lock.replace(declared_krr, 'version = "0.4.99"'))
    assert lockfile_errors(registry_lock.replace(declared_krr, 'version = "0.5.0"'))
    duplicate_package = registry_lock.split("[[package]]", maxsplit=1)[1]
    assert lockfile_errors(registry_lock + "\n[[package]]" + duplicate_package)
    assert lockfile_errors(registry_lock.replace(REGISTRY_SOURCE, "path+file:///tmp/krr"))
    v8 = '\n[[package]]\nname = "v8"\nversion = "152.2.0"\n'
    assert not lockfile_errors(registry_lock + v8)
    viewer = '\n[[package]]\nname = "katana-document-viewer"\nversion = "0.5.17"\n'
    assert lockfile_errors(registry_lock + viewer + 'dependencies = ["v8 152.2.0"]\n' + v8)
    assert lockfile_errors(
        registry_lock.replace(
            "0000000000000000000000000000000000000000000000000000000000000000",
            "invalid",
        )
    )
    return workspace_manifest
