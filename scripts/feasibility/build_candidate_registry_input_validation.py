from __future__ import annotations
from typing import Any
from build_candidate_registry_common import LOOPBACK_URL_RE, PACKAGE_NAME_RE, VERSION_RE, VERSION_REQUIREMENT_PART_RE


class RegistryError(ValueError):
    """An input cannot safely produce a Cargo registry artifact."""


def validate_name(value: str) -> str:
    if not isinstance(value, str) or not PACKAGE_NAME_RE.fullmatch(value) or value.lower() != value:
        raise RegistryError(f"unsafe package name: {value!r}")
    return value


def validate_version(value: str) -> str:
    if not isinstance(value, str) or not VERSION_RE.fullmatch(value):
        raise RegistryError(f"unsupported package version: {value!r}")
    return value


def validate_requirement(value: Any, label: str) -> str:
    if not isinstance(value, str) or not value:
        raise RegistryError(f"{label} must be a non-empty Cargo version requirement")
    parts = value.split(",")
    if not all(VERSION_REQUIREMENT_PART_RE.fullmatch(part) for part in parts):
        raise RegistryError(f"{label} has an invalid Cargo version requirement: {value!r}")
    return value


def validate_boolean(value: Any, label: str, default: bool) -> bool:
    if value is None:
        return default
    if not isinstance(value, bool):
        raise RegistryError(f"{label} must be a boolean")
    return value


def validate_feature_list(value: Any, label: str) -> list[str]:
    if not isinstance(value, list) or not all(isinstance(item, str) and item for item in value):
        raise RegistryError(f"{label} must be a string list")
    return sorted(value)


def package_features(manifest: dict[str, Any]) -> dict[str, list[str]]:
    features = manifest.get("features", {})
    if not isinstance(features, dict):
        raise RegistryError("package features must be a TOML table")
    normalized: dict[str, list[str]] = {}
    for name, members in features.items():
        if not isinstance(name, str) or not name:
            raise RegistryError("package feature names must be non-empty strings")
        normalized[name] = validate_feature_list(members, f"package feature {name!r}")
    return normalized


def validate_loopback_url(value: str, port: int) -> str:
    match = LOOPBACK_URL_RE.fullmatch(value)
    if not 1 <= port <= 65535 or match is None or int(match.group(1)) != port:
        raise RegistryError(
            "base URL must be exactly http://127.0.0.1:<port> with the selected port"
        )
    return value
