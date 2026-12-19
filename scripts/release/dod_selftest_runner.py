"""Aggregate independent DoD self-test suites."""
from __future__ import annotations

import sys


def run_self_test(api: dict[str, object]) -> int:
    pending, accepted_complete, cases = api["build_acceptance_cases"]()
    failures: list[str] = []
    failures.extend(api["link_underline_selftest_failures"]())
    kuc_failures, context = api["kuc_ledger_selftest_failures"](pending, accepted_complete)
    failures.extend(kuc_failures)
    failures.extend(api["kuc_dependency_selftest_failures"](context))
    failures.extend(api["handoff_selftest_failures"]())
    for name in (
        "manifest_freshness_selftest_failures", "visual_reference_selftest_failures",
        "link_metric_selftest_failures", "hover_metric_selftest_failures",
        "text_band_selftest_failures", "sidebar_selftest_failures",
        "table_grid_selftest_failures", "reference_live_selftest_failures",
        "margin_table_selftest_failures", "diagram_control_selftest_failures",
        "html_center_selftest_failures", "native_headless_selftest_failures",
        "ci_runtime_selftest_failures", "release_runtime_selftest_failures",
    ):
        failures.extend(api[name](api))
    failures.extend(api["acceptance_artifact_selftest_failures"](api, cases))
    if failures:
        print("release DoD self-test failed:", file=sys.stderr)
        for failure in failures:
            print(f"- {failure}", file=sys.stderr)
        return 1
    print("release DoD self-test: ok")
    return 0
