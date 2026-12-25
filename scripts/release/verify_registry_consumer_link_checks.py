"""Pure checks for the registry-consumer freshness verifier."""
from __future__ import annotations

import re
from pathlib import Path

from toml_compat import loads as toml_loads


ROOT = Path(__file__).resolve().parents[2]
REGISTRY_SOURCE = "registry+https://github.com/rust-lang/crates.io-index"
VERSION_RE = re.compile(r"^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$")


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
    errors.extend(runtime_graph_errors(metadata))
    for name, expected in EXPECTED_OFFICE_PACKAGES.items():
        errors.extend(exact_registry_package_errors(records, name, expected))
        if sum(p.get("name") == name for p in records) != 1:
            errors.append(f"fresh consumer must not retain another {name} version.")
    zip_versions = [p.get("version") for p in records if p.get("name") == "zip"]
    if not zip_versions or any(not isinstance(v, str) or not v.startswith("9.") for v in zip_versions):
        errors.append("fresh consumer must use ZIP 9 without legacy ZIP versions.")
    return errors


def runtime_graph_errors(metadata: dict) -> list[str]:
    """KDV の通常依存だけを契約とし、KRR 内部の構成や実装ファイルを参照しない。"""
    records = metadata.get("packages")
    if not isinstance(records, list) or not all(isinstance(p, dict) for p in records):
        return ["cargo metadata returned invalid packages."]
    viewers = [p for p in records if p.get("name") == "katana-document-viewer"]
    runtimes = [p for p in records if p.get("name") == "katana-render-runtime"]
    if len(viewers) != 1 or len(runtimes) != 1:
        return ["expected exactly one KDV and one KRR package."]
    runtime = runtimes[0]
    if runtime.get("version") != EXPECTED_KRR_VERSION or runtime.get("source") != REGISTRY_SOURCE:
        return [f"expected registry katana-render-runtime {EXPECTED_KRR_VERSION}."]
    viewer_id, runtime_id = viewers[0].get("id"), runtime.get("id")
    if not isinstance(viewer_id, str) or not isinstance(runtime_id, str):
        return ["missing KDV or KRR package id."]
    resolve = metadata.get("resolve")
    if not isinstance(resolve, dict) or not isinstance(resolve.get("nodes"), list):
        return ["cargo metadata returned no dependency graph."]
    nodes = [node for node in resolve["nodes"] if isinstance(node, dict) and node.get("id") == viewer_id]
    if len(nodes) != 1:
        return ["KDV dependency graph is missing or ambiguous."]
    dependencies = nodes[0].get("deps", [])
    v8_ids = {p["id"] for p in records if p.get("name") == "v8"
              and isinstance(p.get("id"), str)}
    if any(isinstance(dep, dict) and dep.get("pkg") in v8_ids for dep in dependencies):
        return ["KDV must not depend directly on V8."]
    if not any(
        isinstance(dep, dict) and dep.get("pkg") == runtime_id
        and any(isinstance(edge, dict) and "kind" in edge and edge["kind"] is None
                for edge in dep.get("dep_kinds", []))
        for dep in dependencies
    ):
        return ["KDV must link KRR as a normal dependency."]
    return []


def office_conversion_marker_errors(output: str, mode: str) -> list[str]:
    marker = "stage=office.conversion "
    observed = output.count(marker); expected = 1 if mode == "cold" else 0
    if observed == expected:
        return []
    return [f"fresh consumer Office conversion marker mismatch for {mode}: expected {expected}, observed {observed}."]
