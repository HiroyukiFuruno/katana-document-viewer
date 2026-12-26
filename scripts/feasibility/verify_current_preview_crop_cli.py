from __future__ import annotations
import argparse
import json
import sys
from pathlib import Path
from typing import Any
from verify_current_preview_crop_input_validation import VerificationError
from verify_current_preview_crop_input_validation import png_dimensions
from verify_current_preview_crop_input_validation import read_json
from verify_current_preview_crop_input_validation import require_int
from verify_current_preview_crop_input_validation import require_number
from verify_current_preview_crop_input_validation import require_object
from verify_current_preview_crop_input_validation import require_string
from verify_current_preview_crop_input_validation import sha256_file
from verify_current_preview_crop_interaction_validation import validate_interactions
from verify_current_preview_crop_manifest_validation import validate_manifest


def verify(manifest_path: Path, crop_path: Path, full_path: Path, geometry_path: Path) -> dict[str, Any]:
    manifest = read_json(manifest_path, "manifest")
    hashes, sizes, expected_frame, contract = validate_manifest(manifest)
    candidates = {"crop": crop_path, "full": full_path, "geometry": geometry_path}
    for name, path in candidates.items():
        if sha256_file(path, name) != hashes[name]:
            raise VerificationError(f"{name} SHA-256 does not match manifest")
    for name in ("crop", "full"):
        if png_dimensions(candidates[name], name) != sizes[name]:
            raise VerificationError(f"{name} dimensions do not match manifest")

    geometry = read_json(geometry_path, "geometry")
    if require_int(geometry.get("schema_version"), "geometry.schema_version") != 1:
        raise VerificationError("geometry.schema_version must be 1")
    if geometry.get("require_clean_interaction_state") is not True:
        raise VerificationError("geometry.require_clean_interaction_state must be true")
    if require_int(geometry.get("ui_pass_frame_nr"), "geometry.ui_pass_frame_nr", minimum=1) != expected_frame:
        raise VerificationError("geometry.ui_pass_frame_nr does not match expected frame")
    state = require_object(geometry.get("interaction_state"), "geometry.interaction_state")
    if require_int(state.get("completed_ui_frame_nr"), "geometry.interaction_state.completed_ui_frame_nr", minimum=1) != expected_frame:
        raise VerificationError("interaction_state.completed_ui_frame_nr does not match expected frame")
    validate_interactions(state, "geometry.interaction_state")

    preview = require_object(geometry.get("preview_geometry"), "geometry.preview_geometry")
    viewport = require_object(preview.get("viewport"), "geometry.preview_geometry.viewport")
    crop = require_object(preview.get("physical_crop"), "geometry.preview_geometry.physical_crop")
    full = require_object(preview.get("full_screenshot"), "geometry.preview_geometry.full_screenshot")
    if not require_string(full.get("output_name"), "geometry.preview_geometry.full_screenshot.output_name").strip():
        raise VerificationError("geometry.preview_geometry.full_screenshot.output_name must not be empty")
    actual = {
        "config": require_number(geometry.get("configured_font_size"), "geometry.configured_font_size"),
        "font_scale": require_number(geometry.get("pixels_per_point"), "geometry.pixels_per_point"),
        "scroll_y": require_number(preview.get("scroll_y"), "geometry.preview_geometry.scroll_y"),
        "content_top_y": require_number(preview.get("content_top_y"), "geometry.preview_geometry.content_top_y"),
        "full_width": require_int(full.get("width"), "geometry.preview_geometry.full_screenshot.width", minimum=1),
        "full_height": require_int(full.get("height"), "geometry.preview_geometry.full_screenshot.height", minimum=1),
        "viewport": viewport,
        "physical_crop": crop,
    }
    for key in ("x", "y", "width", "height"):
        require_number(viewport.get(key), f"geometry.preview_geometry.viewport.{key}")
        require_int(crop.get(key), f"geometry.preview_geometry.physical_crop.{key}")
    for key, value in actual.items():
        if value != contract[key]:
            raise VerificationError(f"geometry.{key} does not match manifest contract")
    if crop["x"] < 0 or crop["y"] < 0 or crop["x"] + crop["width"] > sizes["full"][0] or crop["y"] + crop["height"] > sizes["full"][1]:
        raise VerificationError("physical crop is outside full image bounds")
    if (crop["x"], crop["y"], crop["width"], crop["height"]) != (
        viewport["x"] * actual["font_scale"], viewport["y"] * actual["font_scale"],
        viewport["width"] * actual["font_scale"], viewport["height"] * actual["font_scale"]
    ):
        raise VerificationError("physical crop does not match 2x viewport geometry")

    return {
        "provenance_verified": True,
        "producer_repo": manifest["producer_repo"],
        "producer_commit": manifest["producer_commit"],
        "fixture": manifest["fixture"],
        "dependency_versions": manifest["dependency_versions"],
        "sha256": hashes,
        "sizes": {key: {"width": size[0], "height": size[1]} for key, size in sizes.items()},
        "ui_frame_nr": expected_frame,
        "visual_status": "not_evaluated",
        "semantic_status": "not_evaluated",
        "interaction_status": "not_evaluated",
        "performance_status": "not_evaluated",
    }


def run_self_tests() -> None:
    """Kept dependency-free so the verifier can smoke-test its own boundaries."""
    from test_current_preview_crop import run_self_tests as test_suite
    test_suite()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--manifest", type=Path)
    parser.add_argument("--crop", type=Path)
    parser.add_argument("--full", type=Path)
    parser.add_argument("--geometry", type=Path)
    parser.add_argument("--expected-fixture", choices=("katana/sample.md", "katana/sample_diagrams.md"))
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        try:
            run_self_tests()
        except (AssertionError, VerificationError, OSError) as error:
            print(f"self-test failed: {error}", file=sys.stderr)
            return 1
        print(json.dumps({"self_test": "passed"}, sort_keys=True))
        return 0
    if any(value is None for value in (args.manifest, args.crop, args.full, args.geometry)):
        parser.error("--manifest, --crop, --full, and --geometry are required unless --self-test is used")
    try:
        result = verify(args.manifest, args.crop, args.full, args.geometry)
        if args.expected_fixture is not None and result["fixture"] != args.expected_fixture:
            raise VerificationError("manifest fixture does not match the scorer fixture")
    except VerificationError as error:
        print(f"verification failed: {error}", file=sys.stderr)
        return 1
    print(json.dumps(result, sort_keys=True))
    return 0
