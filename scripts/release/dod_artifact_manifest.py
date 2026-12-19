"""Acceptance artifact manifest, required-path, and checksum helpers."""
from __future__ import annotations

import hashlib
import pathlib
import re

try:
    from scripts.release.dod_config_core import ROOT
    from scripts.release.dod_config_paths import *
    from scripts.release.dod_source_tracking import required_acceptance_source_integrity_paths
except ModuleNotFoundError:
    from dod_config_core import ROOT
    from dod_config_paths import *
    from dod_source_tracking import required_acceptance_source_integrity_paths

def acceptance_artifact_manifest_errors() -> list[str]:
    manifest_texts: list[str] = []
    for manifest in (
        ROOT / "target/acceptance/kdv-storybook-acceptance-artifacts.sha256",
        ROOT / "target/acceptance/kdv-storybook-live-acceptance-artifacts.sha256",
    ):
        if manifest.is_file() and manifest.stat().st_size > 0:
            manifest_texts.append(manifest.read_text(encoding="utf-8"))
    if not manifest_texts:
        return []
    return acceptance_artifact_manifest_errors_from_text(
        "\n".join(manifest_texts),
        expected_digests=acceptance_artifact_expected_digests(),
    )


def acceptance_artifact_manifest_errors_from_text(
    manifest_text: str, *, expected_digests: dict[str, str]
) -> list[str]:
    manifest_rows = parse_acceptance_artifact_manifest(manifest_text)
    missing = [
        required
        for required in missing_acceptance_artifact_manifest_rows(manifest_text)
    ]
    errors: list[str] = []
    if missing:
        errors.append(
            "acceptance artifact manifest missing required artifact row(s): "
            + ", ".join(missing)
            + "."
        )
    malformed = [
        path
        for path, digest in manifest_rows.items()
        if path in expected_digests and not re.fullmatch(r"[0-9a-fA-F]{64}", digest)
    ]
    if malformed:
        errors.append(
            "acceptance artifact manifest has malformed checksum row(s): "
            + ", ".join(malformed)
            + "."
        )
    mismatched = [
        path
        for path, expected_digest in expected_digests.items()
        if path in manifest_rows and manifest_rows[path].lower() != expected_digest
    ]
    if mismatched:
        errors.append(
            "acceptance artifact manifest checksum mismatch for artifact(s): "
            + ", ".join(mismatched)
            + "."
        )
    return errors


def parse_acceptance_artifact_manifest(manifest_text: str) -> dict[str, str]:
    rows: dict[str, str] = {}
    for line in manifest_text.splitlines():
        parts = line.strip().split(None, 1)
        if len(parts) == 2:
            rows[parts[1]] = parts[0]
    return rows


def acceptance_artifact_expected_digests() -> dict[str, str]:
    digests: dict[str, str] = {}
    for path in required_acceptance_manifest_paths():
        if path.name == "kdv-storybook-acceptance-artifacts.sha256":
            continue
        if path.is_file() and path.stat().st_size > 0:
            relative = str(path.relative_to(ROOT))
            digests[relative] = hashlib.sha256(path.read_bytes()).hexdigest()
    return digests


def missing_acceptance_artifact_manifest_rows(manifest_text: str) -> list[str]:
    return [
        str(path.relative_to(ROOT))
        for path in required_acceptance_manifest_paths()
        if path.name
        not in {
            "kdv-storybook-acceptance-artifacts.sha256",
            "kdv-storybook-live-acceptance-artifacts.sha256",
        }
        and str(path.relative_to(ROOT)) not in manifest_text
    ]


def required_acceptance_file_paths() -> tuple[pathlib.Path, ...]:
    return (
        REQUIRED_ACCEPTANCE_ARTIFACT_PATHS
        + REQUIRED_LIVE_ACCEPTANCE_ARTIFACT_PATHS
        + REQUIRED_ACCEPTANCE_SOURCE_ARTIFACT_PATHS
    )


def required_acceptance_manifest_paths() -> tuple[pathlib.Path, ...]:
    return required_acceptance_file_paths()


def acceptance_artifact_manifest_text() -> str:
    excluded = {
        "kdv-storybook-acceptance-artifacts.sha256",
        "kdv-storybook-live-acceptance-artifacts.sha256",
    }
    return "\n".join(
        f"{'0' * 64}  {path.relative_to(ROOT)}"
        for path in required_acceptance_manifest_paths()
        if path.name not in excluded
    )


def required_acceptance_freshness_paths() -> tuple[pathlib.Path, ...]:
    return required_acceptance_file_paths() + required_acceptance_source_integrity_paths()


def path_label(path: pathlib.Path) -> str:
    try:
        return str(path.relative_to(ROOT))
    except ValueError:
        return str(path)
