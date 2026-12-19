"""Pure checks for the registry-consumer freshness verifier."""
from __future__ import annotations

import json
import re
from pathlib import Path

from toml_compat import loads as toml_loads


ROOT = Path(__file__).resolve().parents[2]
REGISTRY_SOURCE = "registry+https://github.com/rust-lang/crates.io-index"
EXPECTED_V8_VERSION = "152.2.0"
VERSION_RE = re.compile(r"^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$")
ROOT_V8_LINE = re.compile(r"^v8 v(?P<version>[^\s]+)", re.MULTILINE)


def locked_registry_version(name: str, lock_path: Path | None = None) -> str:
    lock = toml_loads((lock_path or ROOT / "Cargo.lock").read_text(encoding="utf-8"))
    matches = [package["version"] for package in lock["package"]
               if package.get("name") == name and package.get("source") == REGISTRY_SOURCE]
    if len(matches) != 1:
        raise ValueError(f"Cargo.lock must contain exactly one registry version of {name}")
    return matches[0]


EXPECTED_KRR_VERSION = locked_registry_version("katana-render-runtime")
EXPECTED_OFFICE_PACKAGES = {name: locked_registry_version(name) for name in (
    "office2pdf", "office2pdf-docx-rs", "office2pdf-umya-spreadsheet")}


def manifest_errors(manifest_path: Path, version: str) -> list[str]:
    text = manifest_path.read_text(encoding="utf-8")
    manifest = toml_loads(text)
    declared = manifest.get("dependencies", {}).get("katana-document-viewer")
    if declared != f"={version}":
        return ["registry consumer must use the exact published KDV version."]
    if "path" in text or "git" in text:
        return ["registry consumer must not use path or git dependencies."]
    return []


def non_registry_source_errors(records: list[dict[str, object]], root_id: str) -> list[str]:
    errors: list[str] = []
    for package in records:
        if package.get("id") == root_id or package.get("source") == REGISTRY_SOURCE:
            continue
        errors.append("fresh consumer resolved a non-registry dependency: "
                      f"{package.get('name')!r} from {package.get('source')!r}.")
    return errors


def exact_registry_package_errors(records: list[dict[str, object]], name: str, version: str) -> list[str]:
    matches = [package for package in records if package.get("name") == name and package.get("version") == version]
    if len(matches) != 1:
        return [f"fresh consumer must resolve exactly {name} {version}."]
    if matches[0].get("source") != REGISTRY_SOURCE:
        return [f"fresh consumer {name} {version} must resolve from crates.io."]
    return []


def package_errors(metadata: dict[str, object], version: str) -> list[str]:
    packages = metadata.get("packages")
    if not isinstance(packages, list):
        return ["cargo metadata did not return packages."]
    resolve = metadata.get("resolve")
    if not isinstance(resolve, dict) or not isinstance(resolve.get("root"), str):
        return ["cargo metadata did not identify the registry consumer root."]
    records = [package for package in packages if isinstance(package, dict)]
    if len(records) != len(packages):
        return ["cargo metadata returned an invalid package record."]
    root_id = resolve["root"]
    errors = non_registry_source_errors(records, root_id)
    matches = [p for p in records if p.get("name") == "katana-document-viewer" and p.get("version") == version]
    if len(matches) != 1:
        errors.append("fresh consumer did not resolve exactly one published KDV package.")
    elif matches[0].get("source") != REGISTRY_SOURCE:
        errors.append("fresh consumer KDV package must resolve from crates.io, not path or git.")
    if any(p.get("name") == "v8" for p in records):
        errors.append("fresh consumer must not add a separate V8 crate.")
    errors.extend(exact_registry_package_errors(records, "katana-render-runtime", EXPECTED_KRR_VERSION))
    for name, expected in EXPECTED_OFFICE_PACKAGES.items():
        errors.extend(exact_registry_package_errors(records, name, expected))
        if sum(p.get("name") == name for p in records) != 1:
            errors.append(f"fresh consumer must not retain another {name} version.")
    zip_versions = [p.get("version") for p in records if p.get("name") == "zip"]
    if not zip_versions or any(not isinstance(v, str) or not v.startswith("9.") for v in zip_versions):
        errors.append("fresh consumer must use ZIP 9 without legacy ZIP versions.")
    return errors


def private_v8_errors(metadata: dict[str, object]) -> list[str]:
    packages = metadata.get("packages")
    if not isinstance(packages, list):
        return ["fresh consumer metadata has no package list."]
    matches = [p for p in packages if isinstance(p, dict) and p.get("name") == "katana-render-runtime" and p.get("version") == EXPECTED_KRR_VERSION and p.get("source") == REGISTRY_SOURCE]
    if len(matches) != 1 or not isinstance(matches[0].get("manifest_path"), str):
        return ["fresh consumer KRR registry manifest is missing or ambiguous."]
    root = Path(matches[0]["manifest_path"]).parent
    try:
        provenance = json.loads((root / "vendor/private-v8/PROVENANCE.json").read_text(encoding="utf-8"))
        build = (root / "build.rs").read_text(encoding="utf-8")
    except (OSError, ValueError) as error:
        return [f"fresh consumer KRR private V8 metadata is unavailable: {error}"]
    if not isinstance(provenance, dict) or provenance.get("version") != EXPECTED_V8_VERSION:
        return [f"fresh consumer KRR must provide private V8 {EXPECTED_V8_VERSION}."]
    if "vendor/private-v8/build.rs" not in build:
        return ["fresh consumer KRR private V8 build integration is missing."]
    return []


def tree_errors(tree: str, inverse: str) -> list[str]:
    errors: list[str] = []
    duplicates = ROOT_V8_LINE.findall(tree)
    if duplicates:
        errors.append("fresh consumer has duplicate V8 versions: " + ", ".join(duplicates))
    if inverse.strip():
        errors.append("fresh consumer must not resolve a separate V8 crate.")
    return errors


def office_conversion_marker_errors(output: str, mode: str) -> list[str]:
    marker = "stage=office.conversion "
    observed = output.count(marker); expected = 1 if mode == "cold" else 0
    if observed == expected:
        return []
    return [f"fresh consumer Office conversion marker mismatch for {mode}: expected {expected}, observed {observed}."]
