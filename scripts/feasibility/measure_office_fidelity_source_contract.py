from __future__ import annotations
import json
from pathlib import Path
from typing import Any
from measure_office_fidelity_common import REPO_ROOT
from measure_office_fidelity_runtime import FidelityError
from measure_office_fidelity_runtime import require_tool, run
from measure_office_fidelity_images import image_dimensions, sha256_file


def installed_version(command: str) -> str:
    return run([require_tool(command), "--version"]).strip()


def load_reference(path: Path) -> dict[str, Any]:
    try:
        reference = json.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError as error:
        raise FidelityError(f"reference config is missing: {path}") from error
    except json.JSONDecodeError as error:
        raise FidelityError(f"reference config is not JSON: {path}") from error
    if reference.get("schema_version") != 1:
        raise FidelityError("reference config schema_version must be 1")
    return reference


def fixture_from_reference(reference: dict[str, Any], kind: str) -> tuple[Path, dict[str, Any]]:
    fixtures = reference.get("fixtures")
    if not isinstance(fixtures, dict) or not isinstance(fixtures.get(kind), dict):
        raise FidelityError(f"reference config has no {kind} fixture")
    fixture_config = fixtures[kind]
    relative_path = fixture_config.get("path")
    expected_hash = fixture_config.get("sha256")
    if not isinstance(relative_path, str) or not isinstance(expected_hash, str):
        raise FidelityError(f"reference config {kind} fixture lacks path or sha256")
    path = REPO_ROOT / relative_path
    if not path.is_file():
        raise FidelityError(f"pinned {kind} fixture is absent: {path}")
    actual_hash = sha256_file(path)
    if actual_hash != expected_hash:
        raise FidelityError(
            f"pinned {kind} fixture hash changed: expected={expected_hash}, actual={actual_hash}"
        )
    return path, fixture_config


def validate_source(reference: dict[str, Any]) -> tuple[dict[str, Any], dict[str, Any]]:
    renderer = reference.get("source_renderer")
    rasterizer = reference.get("rasterizer")
    if not isinstance(renderer, dict) or not isinstance(rasterizer, dict):
        raise FidelityError("reference config lacks renderer or rasterizer")
    command = renderer.get("command")
    expected_version = renderer.get("version")
    if not isinstance(command, str) or not isinstance(expected_version, str):
        raise FidelityError("reference renderer command/version is invalid")
    actual_version = installed_version(command)
    if actual_version != expected_version:
        raise FidelityError(
            f"source renderer version changed: expected={expected_version!r}, actual={actual_version!r}"
        )
    dpi = rasterizer.get("dpi")
    if not isinstance(dpi, int) or dpi <= 0:
        raise FidelityError("reference rasterizer dpi must be a positive integer")
    return renderer, rasterizer


def expected_source_pages(fixture_config: dict[str, Any], source: dict[str, Any], kind: str) -> None:
    expected_count = fixture_config.get("expected_page_count")
    expected_dimensions = fixture_config.get("reference_viewport_px")
    if not isinstance(expected_count, int) or not isinstance(expected_dimensions, list) or len(expected_dimensions) != 2:
        raise FidelityError(f"reference config {kind} page count/viewport is invalid")
    if len(source["pages"]) != expected_count:
        raise FidelityError(
            f"source {kind} page count changed: expected={expected_count}, actual={len(source['pages'])}"
        )
    expected = tuple(int(value) for value in expected_dimensions)
    for page in source["pages"]:
        actual = image_dimensions(page)
        if actual != expected:
            raise FidelityError(
                f"source {kind} viewport changed: expected={expected}, actual={actual}"
            )
