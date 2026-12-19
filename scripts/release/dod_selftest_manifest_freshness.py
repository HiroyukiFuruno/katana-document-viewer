"""Manifest, artifact-dimension, and freshness regression cases."""
from __future__ import annotations

import struct
from datetime import datetime, timezone

try:
    from scripts.release.dod_config_core import ROOT
except ModuleNotFoundError:
    from dod_config_core import ROOT

def manifest_freshness_selftest_failures(api: dict[str, object]) -> list[str]:
    failures: list[str] = []
    complete_manifest = api["acceptance_artifact_manifest_text"]()
    missing_manifest = complete_manifest.replace(
        "target/acceptance/kdv-storybook-text-regression-crops.png",
        "target/acceptance/missing-text-regression-crops.png",
    )
    missing_source_manifest = complete_manifest.replace(
        "target/kdv-storybook-window-html-margin-smoke.png",
        "target/missing-html-margin-smoke.png",
    )
    missing_live_manifest = complete_manifest.replace(
        "target/acceptance/kdv-storybook-live-light-toggle.png",
        "target/acceptance/missing-live-light-toggle.png",
    )
    if api["missing_acceptance_artifact_manifest_rows"](complete_manifest):
        failures.append("complete acceptance artifact manifest must satisfy required rows")
    if "target/missing-source.rs" not in api["missing_acceptance_source_code_files_from_paths"](
        (ROOT / "target/missing-source.rs",)
    ):
        failures.append("source file scanner must detect missing required source file")
    untracked_labels = api["untracked_acceptance_source_code_files_from_labels"](
        ("tracked.rs", "untracked.rs"),
        ("tracked.rs",),
    )
    if untracked_labels != ["untracked.rs"]:
        failures.append("source tracking scanner must detect untracked required source file")
    integrity_errors = api["acceptance_source_integrity_errors_from_labels"](
        missing_labels=("missing.rs",),
        untracked_labels=("untracked.rs",),
    )
    if not any("missing.rs" in error for error in integrity_errors) or not any(
        "untracked.rs" in error for error in integrity_errors
    ):
        failures.append("source integrity scanner must report missing and untracked files")
    missing_rows = api["missing_acceptance_artifact_manifest_rows"](missing_manifest)
    if missing_rows != ["target/acceptance/kdv-storybook-text-regression-crops.png"]:
        failures.append("manifest row scanner must detect missing text regression crop")
    missing_source_rows = api["missing_acceptance_artifact_manifest_rows"](missing_source_manifest)
    if missing_source_rows != ["target/kdv-storybook-window-html-margin-smoke.png"]:
        failures.append("manifest row scanner must detect missing source screenshot rows")
    missing_live_rows = api["missing_acceptance_artifact_manifest_rows"](missing_live_manifest)
    if missing_live_rows != ["target/acceptance/kdv-storybook-live-light-toggle.png"]:
        failures.append("manifest row scanner must detect missing live acceptance rows")
    mismatched_manifest = complete_manifest.replace("0" * 64, "1" * 64, 1)
    mismatch_errors = api["acceptance_artifact_manifest_errors_from_text"](
        mismatched_manifest,
        expected_digests={
            "target/acceptance/kdv-storybook-acceptance-contact-sheet.png": "0" * 64,
            "target/acceptance/kdv-storybook-text-regression-crops.png": "0" * 64,
        },
    )
    if not any("checksum mismatch" in error for error in mismatch_errors):
        failures.append("manifest checksum scanner must detect mismatched artifact digests")
    stale_acceptance_errors = api["acceptance_artifact_freshness_errors_from_mtimes"](
        "2026-06-18T00:00:00+09:00",
        {
            "target/acceptance/kdv-storybook-acceptance-contact-sheet.png": datetime(
                2026, 6, 18, 0, 0, 1, tzinfo=timezone.utc
            ).timestamp(),
        },
    )
    if not any("confirmed_at is older" in error for error in stale_acceptance_errors):
        failures.append("acceptance artifact freshness scanner must reject stale confirmation")
    stale_source_errors = api["acceptance_artifact_freshness_errors_from_mtimes"](
        "2026-06-18T00:00:00+09:00",
        {
            "crates/katana-document-viewer/src/preview_runtime/storybook_score_gate_tests.rs": datetime(
                2026, 6, 18, 0, 0, 1, tzinfo=timezone.utc
            ).timestamp(),
        },
    )
    if not any("source file" in error for error in stale_source_errors):
        failures.append("acceptance freshness scanner must reject stale source changes")
    current_source_freshness_errors = (
        api["acceptance_artifact_source_freshness_errors_from_mtimes"](
            artifact_mtimes={
                "target/acceptance/kdv-storybook-acceptance-contact-sheet.png": datetime(
                    2026, 6, 18, 0, 0, 2, tzinfo=timezone.utc
                ).timestamp(),
            },
            source_mtimes={
                "scripts/release/assert-viewer-recovery-dod.py": datetime(
                    2026, 6, 18, 0, 0, 1, tzinfo=timezone.utc
                ).timestamp(),
            },
        )
    )
    if current_source_freshness_errors:
        failures.append("acceptance source freshness scanner must accept current artifacts")
    stale_source_freshness_errors = (
        api["acceptance_artifact_source_freshness_errors_from_mtimes"](
            artifact_mtimes={
                "target/acceptance/kdv-storybook-acceptance-contact-sheet.png": datetime(
                    2026, 6, 18, 0, 0, 1, tzinfo=timezone.utc
                ).timestamp(),
            },
            source_mtimes={
                "scripts/release/assert-viewer-recovery-dod.py": datetime(
                    2026, 6, 18, 0, 0, 2, tzinfo=timezone.utc
                ).timestamp(),
            },
        )
    )
    if not any("older than required source file" in error for error in stale_source_freshness_errors):
        failures.append("acceptance source freshness scanner must reject stale artifacts")
    future_error = api["confirmed_at_future_error"](
        "2099-01-01T00:00:00+00:00",
        now=datetime(2026, 6, 18, 0, 0, 0, tzinfo=timezone.utc),
    )
    if not future_error:
        failures.append("acceptance timestamp scanner must reject future confirmation")
    png_error = api["png_dimension_error"](
        b"\x89PNG\r\n\x1a\n" + b"\x00\x00\x00\rIHDR" + struct.pack(">II", 10, 20),
        min_width=100,
        min_height=100,
        label="target/acceptance/tiny.png",
    )
    if not png_error or "too small" not in png_error:
        failures.append("acceptance artifact PNG scanner must reject tiny review images")
    invalid_png_error = api["png_dimension_error"](
        b"not a png",
        min_width=100,
        min_height=100,
        label="target/acceptance/not-png.png",
    )
    if not invalid_png_error or "not a PNG" not in invalid_png_error:
        failures.append("acceptance artifact PNG scanner must reject invalid PNG files")
    invalid_ihdr_error = api["png_dimension_error"](
        b"\x89PNG\r\n\x1a\n" + b"\x00\x00\x00\rJUNK" + struct.pack(">II", 200, 200),
        min_width=100,
        min_height=100,
        label="target/acceptance/not-ihdr.png",
    )
    if not invalid_ihdr_error or "missing IHDR" not in invalid_ihdr_error:
        failures.append("acceptance artifact PNG scanner must reject missing IHDR chunk")
    ppm_error = api["ppm_dimension_error"](
        b"P6\n640 480\n255\n" + b"\0" * 32,
        expected_width=1280,
        expected_height=2400,
        label="target/acceptance/preview-crop-reference/broken.ppm",
    )
    if not ppm_error or "wrong dimensions" not in ppm_error:
        failures.append("acceptance artifact PPM scanner must reject wrong dimensions")
    ppm_error = api["ppm_dimension_error"](
        b"P6\n1280 2400\n255\n" + b"\0" * 32,
        expected_width=1280,
        expected_height=2400,
        label="target/acceptance/preview-crop-reference/truncated.ppm",
    )
    if not ppm_error or "truncated" not in ppm_error:
        failures.append("acceptance artifact PPM scanner must reject truncated data")
    return failures
