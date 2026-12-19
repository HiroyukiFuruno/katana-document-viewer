#!/usr/bin/env python3
"""Record and verify source-bound Storybook acceptance artifacts.

This proves byte identity and capture ordering for the paths supplied by the
caller. It does not prove that the supplied paths cover every build input or
establish causal provenance between a build and an artifact.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import sys
import time
from pathlib import Path
from typing import Any


SCHEMA_VERSION = 1


def digest(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def stat_file(path: Path) -> dict[str, Any]:
    if not path.is_file():
        raise ValueError(f"required file is missing: {path}")
    before = path.stat()
    value = digest(path)
    after = path.stat()
    if (before.st_ino, before.st_size, before.st_mtime_ns) != (after.st_ino, after.st_size, after.st_mtime_ns):
        raise ValueError(f"file changed while hashing: {path}")
    return {"path": str(path.resolve()), "sha256": value, "mtime_ns": after.st_mtime_ns,
            "size": after.st_size, "inode": after.st_ino}


def load(path: Path) -> dict[str, Any]:
    try:
        value = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise ValueError(f"cannot read receipt {path}: {error}") from error
    if not isinstance(value, dict):
        raise ValueError("malformed receipt structure")
    if value.get("schema_version") != SCHEMA_VERSION:
        raise ValueError(f"unsupported receipt schema: {value.get('schema_version')!r}")
    state = value.get("state")
    if state not in {"begun", "finished"} or not isinstance(value.get("sources"), list) or not value["sources"]:
        raise ValueError("malformed receipt structure")
    if not isinstance(value.get("begin_ns"), int) or value["begin_ns"] <= 0:
        raise ValueError("malformed receipt begin_ns")
    if state == "finished":
        if not isinstance(value.get("finished_ns"), int) or value["finished_ns"] <= value["begin_ns"]:
            raise ValueError("malformed receipt finished_ns")
        for category in ("binary", "images"):
            if not isinstance(value.get(category), list) or not value[category]:
                raise ValueError(f"malformed receipt {category}")
    return value


def source_records(paths: list[Path]) -> list[dict[str, Any]]:
    if not paths:
        raise ValueError("at least one --source is required")
    normalized = [str(path.resolve()) for path in paths if str(path).strip()]
    if len(normalized) != len(paths) or len(set(normalized)) != len(normalized):
        raise ValueError("source paths must be non-empty and unique")
    return [stat_file(Path(path)) for path in normalized]


def artifact_paths(paths: list[str], label: str) -> list[Path]:
    normalized = [str(Path(path).resolve()) for path in paths if path.strip()]
    if len(normalized) != len(paths) or len(set(normalized)) != len(normalized):
        raise ValueError(f"{label} paths must be non-empty and unique")
    return [Path(path) for path in normalized]


def valid_record(record: Any) -> bool:
    return (isinstance(record, dict) and isinstance(record.get("path"), str) and bool(record["path"])
            and isinstance(record.get("sha256"), str) and len(record["sha256"]) == 64
            and all(isinstance(record.get(key), int) and record[key] >= 0 for key in ("size", "mtime_ns", "inode")))


def same_sources(receipt: dict[str, Any]) -> None:
    seen: set[str] = set()
    for expected in receipt["sources"]:
        if not valid_record(expected):
            raise ValueError("malformed source record")
        if not isinstance(expected["path"], str) or not expected["path"] or expected["path"] in seen:
            raise ValueError("source paths must be non-empty and unique")
        seen.add(expected["path"])
        actual = stat_file(Path(expected["path"]))
        if any(actual[key] != expected[key] for key in ("sha256", "size", "mtime_ns", "inode")):
            raise ValueError(f"source changed during or after capture: {expected['path']}")


def begin(args: argparse.Namespace) -> None:
    sources = source_records([Path(path) for path in args.source])
    now = time.time_ns()
    receipt = {"schema_version": SCHEMA_VERSION, "state": "begun", "begin_ns": now, "sources": sources}
    args.receipt.write_text(json.dumps(receipt, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def finish(args: argparse.Namespace) -> None:
    receipt = load(args.receipt)
    if receipt.get("state") != "begun":
        raise ValueError("finish requires a begun receipt")
    same_sources(receipt)
    begin_ns = int(receipt["begin_ns"])
    binary_paths = artifact_paths(args.binary, "binary")
    image_paths = artifact_paths(args.image, "image")
    all_paths = [record["path"] for record in receipt["sources"]] + [str(path) for path in binary_paths + image_paths]
    if len(all_paths) != len(set(all_paths)):
        raise ValueError("source, binary and image paths must be distinct")
    artifacts = [stat_file(path) for path in binary_paths + image_paths]
    for artifact in artifacts:
        if artifact["mtime_ns"] <= begin_ns:
            raise ValueError(f"artifact was not generated after begin: {artifact['path']}")
    # Re-read sources after artifact collection: a source edit cannot be hidden by mtime alone.
    same_sources(receipt)
    receipt.update({"state": "finished", "binary": artifacts[: len(binary_paths)],
                    "images": artifacts[len(binary_paths):], "finished_ns": time.time_ns()})
    args.receipt.write_text(json.dumps(receipt, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def verify(args: argparse.Namespace) -> None:
    receipt = load(args.receipt)
    if receipt.get("state") != "finished":
        raise ValueError("verify requires a finished receipt")
    same_sources(receipt)
    all_paths: set[str] = {record["path"] for record in receipt["sources"]}
    for category in ("binary", "images"):
        records = receipt.get(category)
        if not isinstance(records, list) or not records:
            raise ValueError(f"malformed {category} records")
        paths = [record.get("path") if isinstance(record, dict) else "" for record in records]
        if any(not path for path in paths) or len(set(paths)) != len(paths) or all_paths.intersection(paths):
            raise ValueError(f"{category} paths must be non-empty and unique")
        all_paths.update(paths)
        for expected in records:
            if not valid_record(expected):
                raise ValueError(f"malformed {category} record")
            actual = stat_file(Path(expected["path"]))
            if actual["sha256"] != expected["sha256"] or actual["size"] != expected["size"]:
                raise ValueError(f"artifact changed after capture: {expected['path']}")


def parser() -> argparse.ArgumentParser:
    root = argparse.ArgumentParser(description=__doc__)
    sub = root.add_subparsers(dest="command", required=True)
    start = sub.add_parser("begin", help="record caller-supplied source files; does not infer source coverage")
    start.add_argument("--receipt", type=Path, required=True)
    start.add_argument("--source", action="append", required=True)
    start.set_defaults(run=begin)
    end = sub.add_parser("finish", help="bind caller-supplied artifacts to the recorded sources")
    end.add_argument("--receipt", type=Path, required=True)
    end.add_argument("--binary", action="append", required=True)
    end.add_argument("--image", action="append", required=True)
    end.set_defaults(run=finish)
    check = sub.add_parser("verify", help="verify byte identity and ordering; does not prove build causality")
    check.add_argument("--receipt", type=Path, required=True)
    check.set_defaults(run=verify)
    return root


def main(argv: list[str] | None = None) -> int:
    try:
        args = parser().parse_args(argv)
        args.run(args)
    except (OSError, ValueError) as error:
        print(f"acceptance provenance: {error}", file=sys.stderr)
        return 1
    print(f"acceptance provenance {args.command} passed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
