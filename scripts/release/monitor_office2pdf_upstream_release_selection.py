from __future__ import annotations
import json
import re
import tomllib
from pathlib import Path
from typing import Any
from monitor_office2pdf_upstream_common import REGISTRY, VERSION


def version_tuple(value: str) -> tuple[int, int, int]:
    match = VERSION.fullmatch(value)
    if match is None:
        raise ValueError(f"unsupported non-stable semver version: {value}")
    return tuple(int(part) for part in match.groups())


def exact_office2pdf(manifest: str) -> str:
    dependency = tomllib.loads(manifest)["workspace"]["dependencies"].get("office2pdf")
    if not isinstance(dependency, dict):
        raise ValueError("office2pdf must use an inline-table exact registry dependency")
    if dependency.get("package") != "office2pdf" or any(key in dependency for key in ("git", "path")):
        raise ValueError("office2pdf must not use a package alias or git/path override")
    value = dependency.get("version")
    if not isinstance(value, str) or not value.startswith("="):
        raise ValueError("office2pdf must use an exact version requirement")
    version_tuple(value[1:])
    return value[1:]


def lock_entry(lockfile: str) -> dict[str, Any]:
    entries = [item for item in tomllib.loads(lockfile).get("package", []) if item.get("name") == "office2pdf"]
    if len(entries) != 1:
        raise ValueError("Cargo.lock must contain exactly one office2pdf package")
    entry = entries[0]
    if entry.get("source") != REGISTRY or not isinstance(entry.get("checksum"), str):
        raise ValueError("office2pdf must resolve from crates.io with a checksum")
    return entry


def latest_unyanked(payload: dict[str, Any]) -> str:
    versions = payload.get("versions")
    if not isinstance(versions, list):
        raise ValueError("crates.io response has no versions list")
    available = [item.get("num") for item in versions if isinstance(item, dict) and not item.get("yanked")]
    stable = [value for value in available if isinstance(value, str) and VERSION.fullmatch(value)]
    if not stable:
        raise ValueError("crates.io has no unyanked stable office2pdf release")
    return max(stable, key=version_tuple)


def release_matches(payload: dict[str, Any], version: str) -> bool:
    return (
        payload.get("tag_name") == f"v{version}"
        and payload.get("draft") is False
        and payload.get("prerelease") is False
    )


def candidate_manifest(manifest: str, candidate: str) -> str:
    current = exact_office2pdf(manifest)
    version_tuple(candidate)
    if version_tuple(candidate) <= version_tuple(current):
        raise ValueError("candidate must be newer than the current exact version")
    pattern = re.compile(r'(?m)^(office2pdf\s*=\s*\{\s*package\s*=\s*"office2pdf",\s*version\s*=\s*)"=[^"]+"(\s*\}\s*)$')
    updated, count = pattern.subn(rf'\g<1>"={candidate}"\g<2>', manifest)
    if count != 1:
        raise ValueError("Cargo.toml must contain exactly one canonical office2pdf dependency line")
    return updated


def decide(current: str, locked: dict[str, Any], crate: dict[str, Any], release: dict[str, Any]) -> dict[str, Any]:
    candidate = latest_unyanked(crate)
    result: dict[str, Any] = {
        "schema_version": 1,
        "dependency": "office2pdf",
        "current": {"version": current, "source": locked["source"], "checksum": locked["checksum"]},
        "upstream": {"crates_io_version": candidate, "release_tag": release.get("tag_name"), "release_url": release.get("html_url")},
        "status": "deferred",
        "reasons": [],
    }
    if not release_matches(release, candidate):
        result["reasons"].append("crates.io candidate does not have a matching published upstream release tag")
        return result
    if version_tuple(candidate) == version_tuple(current):
        result["status"] = "current"
        return result
    if version_tuple(candidate) < version_tuple(current):
        result["reasons"].append("crates.io latest version is older than the pinned dependency")
        return result
    if version_tuple(candidate)[0] != version_tuple(current)[0]:
        result["reasons"].append("major version migration requires a separately reviewed change")
        return result
    result["status"] = "eligible"
    result["candidate"] = {"version": candidate, "release_url": release.get("html_url")}
    return result


def unavailable(current: str, locked: dict[str, Any], error: Exception) -> dict[str, Any]:
    return {"schema_version": 1, "dependency": "office2pdf", "status": "unavailable", "current": {"version": current, "source": locked["source"], "checksum": locked["checksum"]}, "reasons": [str(error)]}


def rejected_after_failure(previous: dict[str, Any], stage: str) -> dict[str, Any]:
    reasons = previous.get("reasons")
    retained = [reason for reason in reasons if isinstance(reason, str)] if isinstance(reasons, list) else []
    return {
        **previous,
        "schema_version": 1,
        "dependency": "office2pdf",
        "status": "rejected",
        "failed_stage": stage,
        "reasons": [*retained, f"candidate {stage} failed"],
    }


def rejected_record_from_path(path: Path, stage: str) -> dict[str, Any]:
    try:
        previous = json.loads(path.read_text(encoding="utf-8"))
        if not isinstance(previous, dict):
            raise ValueError("candidate decision record must be a JSON object")
    except FileNotFoundError:
        previous = {}
    except (json.JSONDecodeError, ValueError) as error:
        previous = {"reasons": [f"previous decision record unavailable: {error}"]}
    return rejected_after_failure(previous, stage)
