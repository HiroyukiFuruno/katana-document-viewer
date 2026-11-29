#!/usr/bin/env python3
"""Run one named test under coverage and report one production Rust file.

This is a diagnosis tool.  It deliberately uses an isolated target directory
and never claims to replace the clean, whole-workspace coverage gate.
"""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import sys
from typing import Sequence


def parse_args(argv: Sequence[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--package", required=True)
    target = parser.add_mutually_exclusive_group(required=True)
    target.add_argument("--lib", action="store_true")
    target.add_argument("--test-target")
    parser.add_argument("--test-filter", required=True)
    parser.add_argument("--source", required=True, help="production Rust file relative to repository root")
    parser.add_argument("--root", type=Path, default=Path.cwd())
    return parser.parse_args(argv)


def production_source(root: Path, value: str) -> Path:
    source = (root / value).resolve()
    try:
        source.relative_to(root.resolve())
    except ValueError as error:
        raise ValueError("--source must remain inside the repository") from error
    name = source.name.lower()
    if (
        source.suffix != ".rs"
        or not source.is_file()
        or "/src/" not in source.as_posix()
        or name.endswith("_test.rs")
        or name.endswith("_tests.rs")
    ):
        raise ValueError("--source must name an existing production Rust source under src/")
    return source


def command_for(args: argparse.Namespace, root: Path, lcov: Path) -> list[str]:
    cargo = os.environ.get("CARGO", "scripts/maintenance/cargo-guard")
    command = [
        cargo, "llvm-cov", "-p", args.package, "--locked",
        "--lcov", "--output-path", str(lcov),
    ]
    if args.lib:
        command.append("--lib")
    else:
        command.extend(["--test", args.test_target])
    # Cargo test's normal substring filter permits one focused run to cover a
    # related group of tests.  An empty or zero-result filter remains refused.
    command.extend(["--", args.test_filter])
    return command


def coverage_for(lcov: Path, source: Path, root: Path) -> tuple[list[int], list[int], list[str]]:
    if not lcov.is_file():
        raise ValueError("cargo llvm-cov did not produce LCOV output")
    active: Path | None = None
    lines: dict[int, int] = {}
    functions: dict[str, int] = {}
    defined_functions: set[str] = set()
    measured_functions: set[str] = set()
    for raw in lcov.read_text().splitlines():
        if raw.startswith("SF:"):
            candidate = Path(raw[3:])
            active = (candidate if candidate.is_absolute() else root / candidate).resolve()
        elif raw == "end_of_record":
            active = None
        elif active == source and raw.startswith("DA:"):
            line, count = raw[3:].split(",", 1)
            line_number = int(line)
            lines[line_number] = lines.get(line_number, 0) + int(count)
        elif active == source and raw.startswith("FN:"):
            _, name = raw[3:].split(",", 1)
            defined_functions.add(name)
            functions.setdefault(name, 0)
        elif active == source and raw.startswith("FNDA:"):
            count, name = raw[5:].split(",", 1)
            measured_functions.add(name)
            functions[name] = functions.get(name, 0) + int(count)
    if not lines:
        raise ValueError("LCOV contains no executable lines for --source")
    missing_measurements = sorted(defined_functions - measured_functions)
    if missing_measurements:
        raise ValueError("LCOV omits FNDA for: " + ", ".join(missing_measurements))
    uncovered = sorted(line for line, count in lines.items() if count == 0)
    uncovered_functions = sorted(name for name, count in functions.items() if count == 0)
    return sorted(lines), uncovered, uncovered_functions


def run(argv: Sequence[str]) -> int:
    args = parse_args(argv)
    root = args.root.resolve()
    source = production_source(root, args.source)
    if not args.test_filter.strip():
        raise ValueError("--test-filter must not be empty")
    lcov = root / "target" / "coverage-focus" / "focus.lcov"
    # A command that fails before producing LCOV must never inherit a prior run.
    lcov.unlink(missing_ok=True)
    command = command_for(args, root, lcov)
    environment = os.environ.copy()
    environment["CARGO_TARGET_DIR"] = str(lcov.parent)
    completed = subprocess.run(
        command, cwd=root, text=True, capture_output=True, check=False, env=environment
    )
    sys.stdout.write(completed.stdout)
    sys.stderr.write(completed.stderr)
    if completed.returncode:
        return completed.returncode
    test_counts = [int(count) for count in re.findall(r"running (\d+) tests?", completed.stdout + completed.stderr)]
    if not test_counts or not any(test_counts):
        raise ValueError("named test filter executed zero tests")
    executable, uncovered, uncovered_functions = coverage_for(lcov, source, root)
    print(json.dumps({
        "kind": "focused-coverage-diagnostic",
        "source": str(source.relative_to(root)),
        "test_filter": args.test_filter,
        "executable_lines": len(executable),
        "uncovered_lines": uncovered,
        "uncovered_functions": uncovered_functions,
        "complete_for_source": not uncovered and not uncovered_functions,
        "full_gate_replaced": False,
    }, sort_keys=True))
    return 0 if not uncovered and not uncovered_functions else 1


def main() -> int:
    try:
        return run(sys.argv[1:])
    except ValueError as error:
        print(f"focused coverage refused: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
