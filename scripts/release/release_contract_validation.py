"""Validation orchestration for the KDV release contract."""
from __future__ import annotations
from pathlib import Path
from release_contract_config import RELEASE_CONTRACT
from release_contract_target import lockfile_errors, manifest_errors, release_contract
from release_contract_dependencies import multi_format_lockfile_errors, multi_format_manifest_errors
from release_contract_sources import adapter_source_errors, cargo_config_errors, integration_contract_errors, multi_format_source_errors, office_font_contract_errors
from release_contract_recipes import justfile_errors, registry_consumer_contract_errors, staged_publish_errors
from release_contract_workflows import kuc_guard_consistency_errors, release_workflow_errors, v8_cache_refresh_errors
from release_contract_boundary_sources import source_text as document_boundary_source_text
from justfile_source import effective_justfile_text
def validate(root: Path, target_version: str) -> list[str]:
    try:
        contract = release_contract(root, target_version)
    except ValueError as error:
        return [str(error)]
    if contract != RELEASE_CONTRACT:
        return [f"unsupported KDV release contract: {contract}"]
    errors = manifest_errors((root / "Cargo.toml").read_text(encoding="utf-8"))
    try:
        boundary_sources = document_boundary_source_text(root)
    except ValueError as error:
        errors.append(str(error))
    else:
        errors.extend(kuc_guard_consistency_errors(
            (root / "scripts/release/assert-viewer-recovery-dod.py").read_text(encoding="utf-8"),
            boundary_sources,
        ))
    errors.extend(lockfile_errors((root / "Cargo.lock").read_text(encoding="utf-8")))
    errors.extend(multi_format_manifest_errors(root, target_version))
    errors.extend(multi_format_lockfile_errors((root / "Cargo.toml").read_text(encoding="utf-8"), (root / "Cargo.lock").read_text(encoding="utf-8")))
    errors.extend(cargo_config_errors(root / ".cargo/config.toml"))
    errors.extend(adapter_source_errors(root))
    errors.extend(integration_contract_errors(root))
    errors.extend(multi_format_source_errors(root))
    errors.extend(office_font_contract_errors(root))
    errors.extend(registry_consumer_contract_errors(root))
    errors.extend(justfile_errors(effective_justfile_text(root / "Justfile")))
    errors.extend(
        staged_publish_errors(
            (root / "scripts/release/publish-crates.sh").read_text(encoding="utf-8")
        )
    )
    errors.extend(
        release_workflow_errors(
            (root / ".github/workflows/release-preflight.yml").read_text(encoding="utf-8"),
            (root / ".github/workflows/release.yml").read_text(encoding="utf-8"),
        )
    )
    errors.extend(
        v8_cache_refresh_errors(
            {
                "CI workflow": (root / ".github/workflows/test-and-build.yml").read_text(
                    encoding="utf-8"
                ),
                "release preflight": (
                    root / ".github/workflows/release-preflight.yml"
                ).read_text(encoding="utf-8"),
                "release workflow": (root / ".github/workflows/release.yml").read_text(
                    encoding="utf-8"
                ),
            }
        )
    )
    return errors
