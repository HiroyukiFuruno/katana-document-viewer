#!/usr/bin/env python3
"""Fail release while required Storybook acceptance evidence is incomplete."""

from __future__ import annotations

import pathlib
import re
import sys
import hashlib
import os
import shutil
import subprocess
import struct
import tomllib
from datetime import datetime, timezone

try:
    from scripts.release.justfile_source import (
        effective_justfile_sources,
        effective_justfile_text,
    )
except ModuleNotFoundError:
    from justfile_source import effective_justfile_sources, effective_justfile_text


try:
    from scripts.release.dod_source_graph import canonical_paths
    from scripts.release.dod_feedback_basics import *
    from scripts.release.dod_kuc_ledger import *
    from scripts.release.dod_kuc_registry import *
    from scripts.release.dod_ledger_contracts import *
    from scripts.release.dod_source_contracts import *
    from scripts.release.dod_runtime_contracts import *
    from scripts.release.dod_acceptance_fixture import *
    from scripts.release.dod_geometry_bands import *
    from scripts.release.dod_image_metrics import *
    from scripts.release.dod_reference_text_metrics import *
    from scripts.release.dod_reference_pair_metrics import *
    from scripts.release.dod_reference_content_metrics import *
    from scripts.release.dod_live_theme_metrics import *
    from scripts.release.dod_live_light_metrics import *
    from scripts.release.dod_live_interaction_metrics import *
    from scripts.release.dod_text_band_metrics import *
    from scripts.release.dod_margin_metrics import *
    from scripts.release.dod_table_section_metrics import *
    from scripts.release.dod_table_grid_metrics import *
    from scripts.release.dod_sidebar_metrics import *
    from scripts.release.dod_diagram_control_metrics import *
    from scripts.release.dod_html_center_metrics import *
    from scripts.release.dod_link_underline_metrics import *
    from scripts.release.dod_hover_highlight_metrics import *
    from scripts.release.dod_freshness_primitives import *
    from scripts.release.dod_selftest_acceptance_cases import *
    from scripts.release.dod_selftest_link_underline import *
    from scripts.release.dod_selftest_kuc_ledger import *
    from scripts.release.dod_selftest_kuc_dependencies import *
    from scripts.release.dod_selftest_manifest_freshness import *
    from scripts.release.dod_selftest_visual_reference import *
    from scripts.release.dod_selftest_link_metrics import *
    from scripts.release.dod_selftest_hover_metrics import *
    from scripts.release.dod_selftest_text_bands import *
    from scripts.release.dod_selftest_sidebar import *
    from scripts.release.dod_selftest_table_grid import *
    from scripts.release.dod_selftest_reference_live import *
    from scripts.release.dod_selftest_margin_table import *
    from scripts.release.dod_selftest_diagram_controls import *
    from scripts.release.dod_selftest_html_center import *
    from scripts.release.dod_selftest_acceptance_artifacts import *
    from scripts.release.dod_selftest_native_headless import *
    from scripts.release.dod_selftest_ci_runtime import *
    from scripts.release.dod_selftest_release_runtime import *
    from scripts.release.dod_selftest_handoff import *
    from scripts.release.dod_cli_runner import run_cli
    from scripts.release.dod_source_tracking import *
    from scripts.release.dod_acceptance_document import *
    from scripts.release.dod_artifact_manifest import *
    from scripts.release.dod_artifact_dimensions import *
    from scripts.release.dod_artifact_content_validators import *
    from scripts.release.dod_artifact_raster import *
    from scripts.release.dod_artifact_crop import *
    from scripts.release.dod_artifact_freshness import *
    from scripts.release.dod_acceptance_contract_text import *
    from scripts.release.dod_selftest_runner import run_self_test
    from scripts.release.dod_artifact_gate import *
    from scripts.release.dod_storybook_gate import (
        storybook_acceptance_errors as validate_storybook_acceptance,
    )
except ModuleNotFoundError:
    from dod_source_graph import canonical_paths
    from dod_feedback_basics import *
    from dod_kuc_ledger import *
    from dod_kuc_registry import *
    from dod_ledger_contracts import *
    from dod_source_contracts import *
    from dod_runtime_contracts import *
    from dod_acceptance_fixture import *
    from dod_geometry_bands import *
    from dod_image_metrics import *
    from dod_reference_text_metrics import *
    from dod_reference_pair_metrics import *
    from dod_reference_content_metrics import *
    from dod_live_theme_metrics import *
    from dod_live_light_metrics import *
    from dod_live_interaction_metrics import *
    from dod_text_band_metrics import *
    from dod_margin_metrics import *
    from dod_table_section_metrics import *
    from dod_table_grid_metrics import *
    from dod_sidebar_metrics import *
    from dod_diagram_control_metrics import *
    from dod_html_center_metrics import *
    from dod_link_underline_metrics import *
    from dod_hover_highlight_metrics import *
    from dod_freshness_primitives import *
    from dod_selftest_acceptance_cases import *
    from dod_selftest_link_underline import *
    from dod_selftest_kuc_ledger import *
    from dod_selftest_kuc_dependencies import *
    from dod_selftest_manifest_freshness import *
    from dod_selftest_visual_reference import *
    from dod_selftest_link_metrics import *
    from dod_selftest_hover_metrics import *
    from dod_selftest_text_bands import *
    from dod_selftest_sidebar import *
    from dod_selftest_table_grid import *
    from dod_selftest_reference_live import *
    from dod_selftest_margin_table import *
    from dod_selftest_diagram_controls import *
    from dod_selftest_html_center import *
    from dod_selftest_acceptance_artifacts import *
    from dod_selftest_native_headless import *
    from dod_selftest_ci_runtime import *
    from dod_selftest_release_runtime import *
    from dod_selftest_handoff import *
    from dod_cli_runner import run_cli
    from dod_source_tracking import *
    from dod_acceptance_document import *
    from dod_artifact_manifest import *
    from dod_artifact_dimensions import *
    from dod_artifact_content_validators import *
    from dod_artifact_raster import *
    from dod_artifact_crop import *
    from dod_artifact_freshness import *
    from dod_acceptance_contract_text import *
    from dod_selftest_runner import run_self_test
    from dod_artifact_gate import *
    from dod_storybook_gate import storybook_acceptance_errors as validate_storybook_acceptance

# この公開入口にある宣言値を、source-bound release contract が参照する。
# 設定自体は責務別モジュールへ移しても、この値は入口に残す。
KUC_REGISTRY_VERSION = "0.8.5"

def main() -> int:
    try:
        canonical_paths()
    except ValueError as error:
        print(f"release DoD source graph: {error}", file=sys.stderr)
        return 1
    return run_cli(globals(), sys.argv)


def self_test() -> int:
    return run_self_test(globals())


def storybook_acceptance_errors(
    acceptance: str, *, verify_artifact_files: bool = True, require_human: bool = True
) -> list[str]:
    return validate_storybook_acceptance(
        acceptance,
        verify_artifact_files=verify_artifact_files,
        require_human=require_human,
        artifact_file_errors=acceptance_artifact_file_errors,
    )


def acceptance_artifact_file_errors(
    _confirmed_at: str, *, include_source_integrity: bool = True
) -> list[str]:
    return collect_acceptance_artifact_file_errors(
        {
            "missing": missing_acceptance_artifact_files,
            "source_integrity": acceptance_source_integrity_errors,
            "manifest": acceptance_artifact_manifest_errors,
            "png": acceptance_artifact_png_errors,
            "ppm": acceptance_artifact_ppm_errors,
            "visual": acceptance_artifact_visual_metric_errors,
            "crop": acceptance_artifact_crop_content_errors,
            "live_theme": acceptance_artifact_live_theme_errors,
            "log": acceptance_artifact_log_errors,
            "scroll": acceptance_artifact_scroll_performance_errors,
            "source_freshness": acceptance_artifact_source_freshness_errors,
        },
        include_source_integrity=include_source_integrity,
    )

if __name__ == "__main__":
    raise SystemExit(main())
