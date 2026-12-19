#!/usr/bin/env python3
"""Bind the complete KDV acceptance set to a provenance receipt.

This proves only the caller-supplied source and artifact sets and their byte
identity. It does not prove build causality or completeness of unknown
dependencies outside the declared tracked set.
"""

from __future__ import annotations

import argparse
import glob
import importlib.util
import json
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import Any

if __package__:
    from scripts.release.acceptance_provenance_contract_sources import (
        ROOT, SELF_SOURCES, production_artifact_set, production_source_set, tracked_files,
    )
else:
    from acceptance_provenance_contract_sources import (
        ROOT, SELF_SOURCES, production_artifact_set, production_source_set, tracked_files,
    )

PROVENANCE = importlib.util.module_from_spec(
    spec := importlib.util.spec_from_file_location("acceptance_provenance", Path(__file__).with_name("acceptance_provenance.py"))
)
assert spec.loader is not None
spec.loader.exec_module(PROVENANCE)
SCHEMA_VERSION = 1


def load_contract(path: Path) -> dict[str, Any]:
    try:
        value = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise ValueError(f"cannot read contract receipt: {error}") from error
    if not isinstance(value, dict):
        raise ValueError("malformed contract receipt")
    if value.get("contract_schema_version") != SCHEMA_VERSION:
        raise ValueError("unsupported contract receipt schema")
    if not isinstance(value.get("state"), str) or not isinstance(value.get("source_paths"), list):
        raise ValueError("malformed contract receipt structure")
    if any(not isinstance(path, str) or not path for path in value["source_paths"]):
        raise ValueError("malformed contract source paths")
    if not isinstance(value.get("binary_paths"), list) or any(not isinstance(path, str) or not path for path in value["binary_paths"]):
        raise ValueError("malformed contract binary paths")
    return value


def resolve_artifact_args(values: list[str] | None, required: list[Path]) -> list[str]:
    return [str(path) for path in required] if values is None else values


def resolve_binary_globs(patterns: list[str], begin_ns: int) -> list[str]:
    resolved: list[str] = []
    for pattern in patterns:
        candidates = []
        for value in glob.glob(pattern, recursive=True):
            path = Path(value)
            if path.is_file() and not path.is_symlink() and path.stat().st_mtime_ns > begin_ns and path.stat().st_mode & 0o111:
                candidates.append(str(path.resolve()))
        if not candidates:
            raise ValueError(f"binary glob has no new executable candidates: {pattern}")
        resolved.extend(sorted(candidates))
    if len(set(resolved)) != len(resolved):
        raise ValueError("binary glob candidates overlap")
    return resolved


def paths_from_records(records: Any, label: str) -> set[str]:
    if not isinstance(records, list) or not records:
        raise ValueError(f"receipt {label} set is empty or malformed")
    values = {record.get("path") if isinstance(record, dict) else "" for record in records}
    if "" in values or len(values) != len(records):
        raise ValueError(f"receipt {label} set contains empty or duplicate paths")
    return values


def begin(args: argparse.Namespace) -> None:
    sources = production_source_set()
    receipt = {"contract_schema_version": SCHEMA_VERSION, "state": "begun",
               "source_paths": [str(path.resolve()) for path in sources],
               "artifact_paths": [str(path.resolve()) for path in production_artifact_set()],
               "binary_paths": [str(Path(path).resolve()) for path in (args.binary or [])],
               "binary_globs": list(args.binary_glob or [])}
    if not receipt["binary_paths"] and not receipt["binary_globs"]:
        raise ValueError("at least one explicit binary or binary glob is required")
    if len(set(receipt["binary_paths"])) != len(receipt["binary_paths"]):
        raise ValueError("binary paths must be non-empty and unique")
    receipt["provenance"] = {"schema_version": PROVENANCE.SCHEMA_VERSION, "state": "begun",
                              "begin_ns": __import__("time").time_ns(),
                              "sources": [PROVENANCE.stat_file(path) for path in sources]}
    args.receipt.write_text(json.dumps(receipt, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def finish(args: argparse.Namespace) -> None:
    receipt = load_contract(args.receipt)
    if receipt.get("state") != "begun" or receipt.get("contract_schema_version") != SCHEMA_VERSION:
        raise ValueError("finish requires a valid begun contract receipt")
    expected = {str(path.resolve()) for path in production_artifact_set()}
    artifact_args = resolve_artifact_args(args.artifact, production_artifact_set())
    supplied = {str(Path(path).resolve()) for path in artifact_args}
    if supplied != expected or len(supplied) != len(artifact_args):
        raise ValueError("artifact arguments must exactly match required acceptance artifacts")
    current_sources = {str(path.resolve()) for path in production_source_set()}
    if set(receipt.get("source_paths", [])) != current_sources:
        raise ValueError("source set changed since begin")
    expected_binary = receipt.get("binary_paths")
    supplied_binary = [str(Path(path).resolve()) for path in (args.binary or [])]
    if not isinstance(expected_binary, list) or supplied_binary != expected_binary:
        raise ValueError("binary paths must match the paths recorded at begin")
    begin_ns = receipt["provenance"]["begin_ns"]
    glob_binary = resolve_binary_globs(receipt.get("binary_globs", []), begin_ns)
    all_binary = supplied_binary + glob_binary
    if len(set(all_binary)) != len(all_binary):
        raise ValueError("explicit and glob binary paths overlap")
    inner = receipt["provenance"]
    with tempfile.NamedTemporaryFile("w", encoding="utf-8", suffix=".json", delete=False) as handle:
        inner_path = Path(handle.name)
        handle.write(json.dumps(inner))
    try:
        PROVENANCE.finish(argparse.Namespace(receipt=inner_path, binary=all_binary, image=artifact_args))
        receipt["provenance"] = json.loads(inner_path.read_text(encoding="utf-8"))
    finally:
        inner_path.unlink(missing_ok=True)
    receipt["state"] = "finished"
    receipt["binary_paths"] = all_binary
    args.receipt.write_text(json.dumps(receipt, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def verify(args: argparse.Namespace) -> None:
    receipt = load_contract(args.receipt)
    if receipt.get("state") != "finished" or receipt.get("contract_schema_version") != SCHEMA_VERSION:
        raise ValueError("verify requires a valid finished contract receipt")
    current_sources = {str(path.resolve()) for path in production_source_set()}
    current_artifacts = {str(path.resolve()) for path in production_artifact_set()}
    recorded_sources = paths_from_records(receipt.get("provenance", {}).get("sources"), "source")
    if set(receipt.get("source_paths", [])) != current_sources or recorded_sources != current_sources:
        raise ValueError("receipt source set does not match current required source set")
    if set(receipt.get("artifact_paths", [])) != current_artifacts:
        raise ValueError("receipt artifact set does not match current required artifact set")
    recorded_images = paths_from_records(receipt.get("provenance", {}).get("images"), "images")
    if recorded_images != current_artifacts:
        raise ValueError("receipt image records do not match current required artifact set")
    recorded_binary = paths_from_records(receipt.get("provenance", {}).get("binary"), "binary")
    if recorded_binary != set(receipt.get("binary_paths", [])):
        raise ValueError("receipt binary records do not match begin binary paths")
    with tempfile.NamedTemporaryFile("w", encoding="utf-8", suffix=".json", delete=False) as handle:
        inner = Path(handle.name)
        handle.write(json.dumps(receipt["provenance"]))
    try:
        PROVENANCE.verify(argparse.Namespace(receipt=inner))
    finally:
        inner.unlink(missing_ok=True)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    for name, function in (("begin", begin), ("finish", finish), ("verify", verify)):
        command = sub.add_parser(name, help=function.__name__)
        command.add_argument("--receipt", type=Path, required=True)
        if name == "begin":
            command.add_argument("--binary", action="append")
            command.add_argument("--binary-glob", action="append")
        elif name == "finish":
            command.add_argument("--binary", action="append")
            command.add_argument("--artifact", action="append")
        command.set_defaults(run=function)
    try:
        args = parser.parse_args(argv)
        args.run(args)
    except (OSError, ValueError, json.JSONDecodeError, subprocess.SubprocessError) as error:
        print(f"acceptance provenance contract: {error}", file=sys.stderr)
        return 1
    print(f"acceptance provenance contract {args.command} passed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
