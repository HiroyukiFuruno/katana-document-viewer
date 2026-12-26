"""Justfile, staged publish, and registry consumer checks."""
from __future__ import annotations
from pathlib import Path
import re
from release_contract_config import *
def justfile_errors(justfile: str) -> list[str]:
    required = (
        'COVERAGE_MIN_LINES := "100"',
        'COVERAGE_MAX_UNCOVERED_LINES := "0"',
        'COVERAGE_TOOLCHAIN := "1.97.1"',
        "--fail-under-functions 100 --fail-under-lines {{COVERAGE_MIN_LINES}} --fail-uncovered-functions 0 --fail-uncovered-lines {{COVERAGE_MAX_UNCOVERED_LINES}}",
        "_check: release-contract-source-check fmt-check",
        "release-contract-source-check:",
        "release-contract-check: release-contract-source-check",
        "semver-check:\n    CARGO_BUILD_JOBS=1 {{CARGO}} semver-checks check-release -p katana-document-viewer",
        "verify-release-contract.py --self-test",
        "verify-release-contract.py --target-version \"{{TAG}}\"",
        "{{CARGO}} test -p katana-document-viewer --test browser_session_adapter_contract --locked",
        "release-verify: release-contract-check semver-check",
        "KDV_RELEASE_VERIFICATION=1 just check\n    {{CARGO}} clean --profile dev",
        "{{CARGO}} clean --profile dev\n    {{CARGO}} clean --profile release\n    {{RTK_CMD}}just coverage\n    {{VERIFICATION_STATE}} admit --require check --require coverage\n    {{CARGO}} clean --target-dir target/llvm-cov-target",
        'COVERAGE_TARGET_PACKAGES := "-p katana-document-viewer"',
        "coverage-v8-refresh: coverage-admission\n    RUSTUP_TOOLCHAIN={{COVERAGE_TOOLCHAIN}} {{CARGO}} clean --target-dir target/llvm-cov-target",
        "RUSTUP_TOOLCHAIN={{COVERAGE_TOOLCHAIN}} DEBUG=true {{CARGO}} llvm-cov",
        "coverage:\n    {{VERIFICATION_STATE}} run --stage coverage-preflight\n    {{VERIFICATION_STATE}} run --stage coverage",
        "coverage-missing: coverage",
        "coverage-admission:\n    {{VERIFICATION_STATE}} admit --coverage-start",
        "document-surface-boundary-check:",
        "scripts/document-surface-boundary-check.sh",
        "test_kuc_consumer_graph.py",
        "no_reintroduced_manual_storybook_action_contracts",
        "v8-runtime-check:",
        "verify-v8-runtime-singleton.py",
        "office-profiling-stage-check:",
        "verify-office-profiling-stages.py",
        "office-performance-harness-check:",
        "measure-office-first-frame.py --self-test",
        "office-fidelity-harness-check:",
        "measure-office-fidelity.py --self-test",
        "measure-office-fidelity.py --verify-record",
        "verify-registry-consumer-link.py --self-test",
        "release-governance-check:",
        "verify-issue-governance.py --self-test",
        "post-release-cleanup.py --self-test",
    )
    missing = [token for token in required if token not in justfile]
    errors = ["release contract recipes are incomplete: " + ", ".join(missing) + "."] if missing else []
    for line in justfile.splitlines():
        if line.lstrip().startswith("#"):
            continue
        if "KUC_ROOT" in line or re.search(
            r"(?:-p|--package)[=\s]+katana-ui-core\b|(?:^|[ /])katana-ui-core/(?:src|tests|Cargo.toml)", line
        ):
            errors.append("KDV recipes must exercise KDV consumers without a KUC checkout")
            break
    return errors


def staged_publish_errors(script: str) -> list[str]:
    ordered = (
        "cargo publish -p katana-document-viewer --locked",
        "wait_until_published katana-document-viewer",
        "verify-registry-consumer-link.py",
    )
    positions = [script.find(token) for token in ordered]
    publishes_adapter = "cargo publish -p katana-document-viewer-kuc" in script
    if (
        all(position >= 0 for position in positions)
        and positions == sorted(positions)
        and not publishes_adapter
    ):
        return []
    return [
        "publish script must publish only the KDV core crate, await its registry entry, "
        "and link a fresh registry consumer."
    ]


def registry_consumer_contract_errors(root: Path) -> list[str]:
    manifest_path = root / "tools/kdv-v8-registry-consumer/Cargo.toml"
    source_path = root / "tools/kdv-v8-registry-consumer/src/main.rs"
    verifier_path = root / "scripts/release/verify-registry-consumer-link.py"
    checks_path = root / "scripts/release/verify_registry_consumer_link_checks.py"
    errors: list[str] = []
    if not manifest_path.is_file():
        errors.append("V8 registry consumer manifest is missing.")
    else:
        manifest = manifest_path.read_text(encoding="utf-8")
        if 'katana-document-viewer = "__KDV_VERSION__"' not in manifest:
            errors.append("V8 registry consumer must substitute an exact KDV version.")
        if "path" in manifest or "git" in manifest:
            errors.append("V8 registry consumer template must not contain path or git overrides.")
    if not source_path.is_file():
        errors.append("V8 registry consumer link source is missing.")
    elif "KrrMathRenderEngine::render_display_svg" not in source_path.read_text(encoding="utf-8"):
        errors.append("V8 registry consumer must link KDV's public KRR entrypoint.")
    if not verifier_path.is_file():
        errors.append("V8 registry consumer verifier is missing.")
    else:
        verifier = verifier_path.read_text(encoding="utf-8")
        for token in ('"metadata"', '"build"', "verify_registry_consumer_link_checks"):
            if token not in verifier:
                errors.append(f"V8 registry consumer verifier is missing {token}.")
    if not checks_path.is_file():
        errors.append("V8 registry consumer checks are missing.")
    elif REGISTRY_SOURCE not in checks_path.read_text(encoding="utf-8"):
        errors.append(f"V8 registry consumer checks are missing {REGISTRY_SOURCE}.")
    return errors
