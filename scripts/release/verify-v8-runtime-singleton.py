#!/usr/bin/env python3
"""Verify the KDV runtime dependency and exercise its public rendering API."""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path
from unittest.mock import patch

from verify_registry_consumer_link_checks import runtime_graph_errors
from verify_registry_consumer_link_selftest import registry_metadata

ROOT = Path(__file__).resolve().parents[2]


def run(command: list[str]) -> str:
    completed = subprocess.run(
        command,
        cwd=ROOT,
        check=False,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    if completed.returncode != 0:
        joined = " ".join(command)
        raise RuntimeError(f"{joined} failed:\n{completed.stdout}{completed.stderr}")
    return completed.stdout


def validation_errors(*, include_link: bool = True) -> list[str]:
    metadata = json.loads(run(["cargo", "metadata", "--locked", "--format-version", "1"]))
    errors = runtime_graph_errors(metadata)
    if errors:
        return errors

    if include_link:
        run(
            [
                "cargo",
                "test",
                "-p",
                "katana-document-viewer",
                "--test",
                "v8_runtime_link_contract",
                "--locked",
                "--",
                "--test-threads=1",
            ]
        )
    return []


def self_test() -> None:
    metadata = json.dumps(registry_metadata())
    with patch(__name__ + ".run", side_effect=[metadata]) as execute:
        assert not validation_errors(include_link=False)
        assert execute.call_count == 1
    with patch(__name__ + ".run", side_effect=[metadata, ""]) as execute:
        assert not validation_errors()
        assert "v8_runtime_link_contract" in execute.call_args.args[0]
    with patch(__name__ + ".run", side_effect=['{"packages": []}']):
        assert validation_errors()
    output = run([sys.executable, "-c", "import sys; print('{}'); print('download diagnostic', file=sys.stderr)"])
    assert json.loads(output) == {}
    try:
        run([sys.executable, "-c", "import sys; print('stdout evidence'); print('stderr evidence', file=sys.stderr); sys.exit(2)"])
    except RuntimeError as error:
        assert "stdout evidence" in str(error) and "stderr evidence" in str(error)
    else:
        raise AssertionError("failed subprocess must retain diagnostics")


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument(
        "--metadata-only", action="store_true",
        help="check dependency metadata only; skip the Rust link test (not a release gate)",
    )
    args = parser.parse_args()
    if args.self_test:
        self_test()
        print("KDV runtime dependency self-test passed")
        return 0
    try:
        errors = validation_errors(include_link=not args.metadata_only)
    except RuntimeError as error:
        print(f"KDV runtime dependency check failed: {error}")
        return 1
    if errors:
        for error in errors:
            print(f"KDV runtime dependency check failed: {error}")
        return 1
    suffix = " (metadata only; link test not run)" if args.metadata_only else ""
    print(f"KDV runtime dependency check passed{suffix}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
