"""Acceptance source-integrity and local overlay checks."""
from __future__ import annotations

import tomllib

try:
    from scripts.release.dod_source_tracking import missing_acceptance_source_code_files, untracked_acceptance_source_code_files
    from scripts.release.dod_config_core import *
    from scripts.release.dod_config_paths import *
except ModuleNotFoundError:
    from dod_source_tracking import missing_acceptance_source_code_files, untracked_acceptance_source_code_files
    from dod_config_core import *
    from dod_config_paths import *

def acceptance_source_integrity_errors() -> list[str]:
    return acceptance_source_integrity_errors_from_labels(
        missing_labels=tuple(missing_acceptance_source_code_files()),
        untracked_labels=tuple(untracked_acceptance_source_code_files()),
    )


def acceptance_source_integrity_errors_from_labels(
    *, missing_labels: tuple[str, ...], untracked_labels: tuple[str, ...]
) -> list[str]:
    errors: list[str] = []
    if missing_labels:
        errors.append(
            "acceptance source file missing: "
            + ", ".join(missing_labels)
            + "."
        )
    if untracked_labels:
        errors.append(
            "acceptance source file is not tracked by git: "
            + ", ".join(untracked_labels)
            + "."
        )
    return errors


def local_runtime_patch_overlay_errors() -> list[str]:
    if not LOCAL_CARGO_CONFIG.exists():
        return []
    return local_runtime_patch_overlay_errors_from_toml(
        LOCAL_CARGO_CONFIG.read_text(encoding="utf-8")
    )


def local_runtime_patch_overlay_errors_from_toml(config_toml: str) -> list[str]:
    if not config_toml.strip():
        return []
    try:
        config = tomllib.loads(config_toml)
    except tomllib.TOMLDecodeError:
        return [".cargo/config.toml is not valid TOML."]
    patches = config.get("patch")
    if not isinstance(patches, dict):
        return []
    crates_io = patches.get("crates-io")
    if not isinstance(crates_io, dict):
        return []
    runtime = crates_io.get("katana-render-runtime")
    if not isinstance(runtime, dict) or not isinstance(runtime.get("path"), str):
        return []
    return [
        "local katana-render-runtime path patch is not allowed in .cargo/config.toml."
    ]
