from __future__ import annotations
import tempfile
from pathlib import Path
from toml_compat import loads as toml_loads
from release_contract_config import FIXED_ENGINE_TRANSITIVES, KUC_VERSION, LINUX_SANDBOX_DEPENDENCIES, REGISTRY_SOURCE
from release_contract_target import selected_engines
from release_contract_dependencies import multi_format_lockfile_errors
from release_contract_recipes import registry_consumer_contract_errors, staged_publish_errors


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
