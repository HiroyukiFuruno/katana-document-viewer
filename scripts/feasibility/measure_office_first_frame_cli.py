from __future__ import annotations
import argparse
import json
import platform
from pathlib import Path
from measure_office_first_frame_common import ACCEPTANCE_TEST_NAME, BASELINE_TEST_NAME, OFFICE_REQUIRED_STAGES
from measure_office_first_frame_build_probe import build_test_command
from measure_office_first_frame_measurement_run import execute_measurement
from measure_office_first_frame_measurement_stats import normalized_sha256
from measure_office_first_frame_measurement_stats import parse_first_frame_elapsed_ms
from measure_office_first_frame_measurement_stats import parse_peak_rss_bytes
from measure_office_first_frame_measurement_stats import parse_stage_elapsed
from measure_office_first_frame_measurement_stats import parse_stage_occurrences
from measure_office_first_frame_measurement_stats import percentile
from measure_office_first_frame_build_probe import prepare_test_binary
from measure_office_first_frame_measurement_stats import sha256
from measure_office_first_frame_measurement_stats import summarize


def parser() -> argparse.ArgumentParser:
    argument_parser = argparse.ArgumentParser(
        description="Run separate cold KDV PPTX first-frame processes and summarize p50/p95/RSS."
    )
    argument_parser.add_argument("--fixture", type=Path)
    argument_parser.add_argument("--expected-sha256")
    argument_parser.add_argument("--iterations", type=int, default=5)
    argument_parser.add_argument("--baseline-iterations", type=int)
    argument_parser.add_argument("--output", type=Path)
    argument_parser.add_argument("--replace-output", action="store_true")
    argument_parser.add_argument("--cargo", default="cargo")
    argument_parser.add_argument("--time", dest="time_binary", default="/usr/bin/time")
    argument_parser.add_argument("--require-stage", action="append", default=[])
    argument_parser.add_argument("--self-test", action="store_true")
    return argument_parser


def self_test() -> None:
    assert percentile([10, 20, 30, 40, 50], 0.50) == 30
    assert percentile([10, 20, 30, 40, 50], 0.95) == 50
    assert summarize([10, 20, 30, 40, 50]) == {
        "minimum": 10,
        "p50": 30,
        "p95": 50,
        "maximum": 50,
    }
    assert normalized_sha256("A" * 64) == "a" * 64
    traces = parse_stage_elapsed(
        "[KDV_TRACE] stage=office.worker_spawn elapsed_ms=12\n"
        "[KDV_TRACE] stage=office.worker_spawn session=42 source=0123456789abcdef elapsed_ms=3\n"
        "[KDV_TRACE] stage=office.raster elapsed_ms=9\n"
    )
    assert traces == {"office.worker_spawn": 15, "office.raster": 9}
    assert parse_stage_occurrences(
        "[KDV_TRACE] stage=office.conversion source=0123456789abcdef session=42 elapsed_ms=12\n"
        "[KDV_TRACE] stage=office.conversion session=42 source=0123456789abcdef elapsed_ms=3\n"
    ) == {"office.conversion": 2}
    assert parse_first_frame_elapsed_ms(
        "[KDV_ACCEPTANCE] stage=first_frame elapsed_ms=123\n"
    ) == [123]
    assert parse_peak_rss_bytes("152862720 maximum resident set size") == 152862720
    assert parse_peak_rss_bytes("Maximum resident set size (kbytes): 2048") == 2_097_152
    assert build_test_command(Path("/tmp/office-test"), ACCEPTANCE_TEST_NAME)[0] == "/tmp/office-test"
    print("office first-frame measurement harness: self-test passed")


def main() -> None:
    arguments = parser().parse_args()
    if arguments.self_test:
        self_test()
        return
    if (
        arguments.fixture is None
        or arguments.expected_sha256 is None
        or arguments.output is None
    ):
        raise SystemExit(
            "--fixture, --expected-sha256, and --output are required unless --self-test is used"
        )
    if arguments.iterations < 2:
        raise SystemExit("--iterations must be at least 2 for a distribution")
    baseline_iterations = arguments.baseline_iterations or arguments.iterations
    if baseline_iterations < 2:
        raise SystemExit("--baseline-iterations must be at least 2 for a distribution")
    fixture = arguments.fixture.resolve()
    if not fixture.is_file() or fixture.suffix.lower() != ".pptx":
        raise SystemExit(f"--fixture must name an existing PPTX: {fixture}")
    try:
        expected_sha256 = normalized_sha256(arguments.expected_sha256)
    except ValueError as error:
        raise SystemExit(str(error)) from error
    fixture_sha256 = sha256(fixture)
    if fixture_sha256 != expected_sha256:
        raise SystemExit(
            "fixture SHA-256 does not match --expected-sha256: "
            f"expected {expected_sha256}, got {fixture_sha256}"
        )
    output = arguments.output.resolve()
    if output.exists() and not arguments.replace_output:
        raise SystemExit(f"refusing to overwrite existing evidence: {output}")
    required_stages = tuple(arguments.require_stage) or OFFICE_REQUIRED_STAGES
    test_binary, preparation_command = prepare_test_binary(arguments.cargo)

    baseline_measurements = [
        execute_measurement(
            None,
            test_binary,
            arguments.time_binary,
            BASELINE_TEST_NAME,
            (),
        )
        for _ in range(baseline_iterations)
    ]
    baseline_peak_rss_bytes = summarize(
        [measurement["peak_rss_bytes"] for measurement in baseline_measurements]
    )

    measurements = [
        execute_measurement(
            fixture,
            test_binary,
            arguments.time_binary,
            ACCEPTANCE_TEST_NAME,
            required_stages,
        )
        for _ in range(arguments.iterations)
    ]
    for measurement in measurements:
        measurement["peak_rss_delta_from_noop_bytes"] = (
            measurement["peak_rss_bytes"] - baseline_peak_rss_bytes["p50"]
        )
    stage_summary = {
        stage: summarize([measurement["stage_elapsed_ms"][stage] for measurement in measurements])
        for stage in required_stages
    }
    stage_occurrence_summary = {
        stage: summarize(
            [measurement["stage_occurrences"].get(stage, 0) for measurement in measurements]
        )
        for stage in required_stages
    }
    report = {
        "fixture": {
            "name": fixture.name,
            "sha256": fixture_sha256,
            "expected_sha256": expected_sha256,
            "bytes": fixture.stat().st_size,
        },
        "iterations": arguments.iterations,
        "cold_process": True,
        "preparation_command": preparation_command,
        "command": build_test_command(test_binary, ACCEPTANCE_TEST_NAME),
        "baseline": {
            "test_name": BASELINE_TEST_NAME,
            "iterations": baseline_iterations,
            "measurements": baseline_measurements,
            "summary": {
                "elapsed_ms": summarize(
                    [measurement["elapsed_ms"] for measurement in baseline_measurements]
                ),
                "peak_rss_bytes": baseline_peak_rss_bytes,
            },
        },
        "platform": platform.platform(),
        "measurements": measurements,
        "summary": {
            "elapsed_ms": summarize([measurement["elapsed_ms"] for measurement in measurements]),
            "first_frame_elapsed_ms": summarize(
                [measurement["first_frame_elapsed_ms"] for measurement in measurements]
            ),
            "peak_rss_bytes": summarize(
                [measurement["peak_rss_bytes"] for measurement in measurements]
            ),
            "peak_rss_delta_from_noop_bytes": summarize(
                [measurement["peak_rss_delta_from_noop_bytes"] for measurement in measurements]
            ),
            "stage_elapsed_ms": stage_summary,
            "stage_occurrences": stage_occurrence_summary,
        },
    }
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(f"wrote cold first-frame evidence: {output}")
