from __future__ import annotations
import re
from typing import Any
from verify_current_preview_crop_common import SEMVER
from verify_current_preview_crop_input_validation import VerificationError
from verify_current_preview_crop_input_validation import require_int
from verify_current_preview_crop_input_validation import require_number
from verify_current_preview_crop_input_validation import require_object
from verify_current_preview_crop_input_validation import require_string


def validate_manifest(manifest: dict[str, Any]) -> tuple[dict[str, str], dict[str, tuple[int, int]], int, dict[str, Any]]:
    if require_int(manifest.get("schema_version"), "manifest.schema_version") != 1:
        raise VerificationError("manifest.schema_version must be 1")
    if manifest.get("producer_repo") != "https://github.com/HiroyukiFuruno/KatanA":
        raise VerificationError("manifest.producer_repo is not the declared KatanA repository")
    commit = require_string(manifest.get("producer_commit"), "manifest.producer_commit")
    if re.fullmatch(r"[0-9a-fA-F]{40}", commit) is None:
        raise VerificationError("manifest.producer_commit must be a full 40-character hash")
    if manifest.get("fixture") not in ("katana/sample_diagrams.md", "katana/sample.md"):
        raise VerificationError("manifest.fixture is not an allowed fixture")

    versions = require_object(manifest.get("dependency_versions"), "manifest.dependency_versions")
    for key in ("KDV", "KUC", "KRR"):
        version = require_string(versions.get(key), f"manifest.dependency_versions.{key}")
        if SEMVER.fullmatch(version) is None:
            raise VerificationError(f"manifest.dependency_versions.{key} must be a valid SemVer string")

    hashes_obj = require_object(manifest.get("sha256"), "manifest.sha256")
    hashes: dict[str, str] = {}
    for key in ("crop", "full", "geometry"):
        digest = require_string(hashes_obj.get(key), f"manifest.sha256.{key}")
        if re.fullmatch(r"[0-9a-fA-F]{64}", digest) is None:
            raise VerificationError(f"manifest.sha256.{key} must be a SHA-256 hex digest")
        hashes[key] = digest.lower()

    sizes_obj = require_object(manifest.get("sizes"), "manifest.sizes")
    sizes: dict[str, tuple[int, int]] = {}
    for key, expected in (("crop", (1280, 2400)), ("full", (2565, 4774))):
        size = require_object(sizes_obj.get(key), f"manifest.sizes.{key}")
        actual = (
            require_int(size.get("width"), f"manifest.sizes.{key}.width", minimum=1),
            require_int(size.get("height"), f"manifest.sizes.{key}.height", minimum=1),
        )
        if actual != expected:
            raise VerificationError(f"manifest.sizes.{key} must be {expected[0]}x{expected[1]}")
        sizes[key] = actual

    frame = require_int(manifest.get("expected_ui_frame_nr"), "manifest.expected_ui_frame_nr", minimum=1)
    contract = require_object(manifest.get("geometry_contract"), "manifest.geometry_contract")
    expected_geometry: dict[str, Any] = {
        "config": 14,
        "font_scale": 2,
        "scroll_y": 0,
        "viewport": {"x": 44, "y": 134, "width": 1187, "height": 2225},
        "physical_crop": {"x": 88, "y": 268, "width": 2374, "height": 4450},
        "content_top_y": 134,
        "full_width": 2565,
        "full_height": 4774,
    }
    for key, expected in expected_geometry.items():
        if contract.get(key) != expected:
            raise VerificationError(f"manifest.geometry_contract.{key} does not match the required geometry")
    for key in ("config", "font_scale", "scroll_y", "content_top_y"):
        require_number(contract.get(key), f"manifest.geometry_contract.{key}")
    for group in ("viewport", "physical_crop"):
        values = require_object(contract[group], f"manifest.geometry_contract.{group}")
        for key in ("x", "y", "width", "height"):
            validator = require_number if group == "viewport" else require_int
            validator(values.get(key), f"manifest.geometry_contract.{group}.{key}")
    for key in ("full_width", "full_height"):
        require_int(contract.get(key), f"manifest.geometry_contract.{key}")
    return hashes, sizes, frame, contract
