from __future__ import annotations
import os
import subprocess
import time
from pathlib import Path
from typing import Any
from measure_office_first_frame_common import ACCEPTANCE_TEST_NAME
from measure_office_first_frame_build_probe import build_test_command
from measure_office_first_frame_measurement_stats import parse_first_frame_elapsed_ms
from measure_office_first_frame_measurement_stats import parse_peak_rss_bytes
from measure_office_first_frame_measurement_stats import parse_stage_elapsed
from measure_office_first_frame_measurement_stats import parse_stage_occurrences
from measure_office_first_frame_measurement_stats import time_prefix


def execute_measurement(
    fixture: Path | None,
    test_binary: Path,
    time_binary: str,
    test_name: str,
    required_stages: tuple[str, ...],
) -> dict[str, Any]:
    environment = os.environ.copy()
    environment["DEBUG"] = "true"
    if fixture is not None:
        environment.update(
            {
                "KDV_ACCEPTANCE_FIXTURE_DIR": str(fixture.parent),
                "KDV_ACCEPTANCE_FIXTURE_NAME": fixture.name,
            }
        )
    command = [*time_prefix(time_binary), *build_test_command(test_binary, test_name)]
    started = time.monotonic_ns()
    completed = subprocess.run(
        command,
        env=environment,
        check=False,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    elapsed_ms = (time.monotonic_ns() - started) // 1_000_000
    output = completed.stdout + completed.stderr
    if completed.returncode != 0:
        tail = output[-4000:]
        raise RuntimeError(
            "measurement command failed "
            f"with exit code {completed.returncode}:\n{tail}"
        )

    stage_elapsed_ms = parse_stage_elapsed(output)
    stage_occurrences = parse_stage_occurrences(output)
    missing_stages = [stage for stage in required_stages if stage not in stage_elapsed_ms]
    if missing_stages:
        raise RuntimeError(
            "KDV trace is incomplete; required stages missing: "
            + ", ".join(missing_stages)
        )
    if (
        test_name == ACCEPTANCE_TEST_NAME
        and stage_occurrences.get("office.conversion") != 1
    ):
        raise RuntimeError(
            "unchanged-source reuse failed: expected one office.conversion across "
            "the first, resized, and repeated frames"
        )
    first_frame_elapsed_ms: int | None = None
    if test_name == ACCEPTANCE_TEST_NAME:
        first_frame_samples = parse_first_frame_elapsed_ms(output)
        if len(first_frame_samples) != 1:
            raise RuntimeError(
                "first-frame trace is incomplete: expected one first_frame measurement"
            )
        first_frame_elapsed_ms = first_frame_samples[0]
    peak_rss_bytes = parse_peak_rss_bytes(output)
    if peak_rss_bytes is None:
        raise RuntimeError("peak RSS was not emitted by the selected time command")
    return {
        "elapsed_ms": elapsed_ms,
        "first_frame_elapsed_ms": first_frame_elapsed_ms,
        "peak_rss_bytes": peak_rss_bytes,
        "stage_elapsed_ms": stage_elapsed_ms,
        "stage_occurrences": stage_occurrences,
    }
