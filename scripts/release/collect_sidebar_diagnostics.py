#!/usr/bin/env python3
"""Record Linux sidebar inputs, outputs and trace for each capture attempt."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import time
from pathlib import Path
from typing import Any

if __package__:
    from .sidebar_source import source_identifier, changed_inputs
else:
    from sidebar_source import source_identifier, changed_inputs


SCHEMA_VERSION = 1


def absolute(path: Path) -> str:
    return str(path.expanduser().resolve(strict=False))


def sha256(path: Path) -> str | None:
    if not path.is_file():
        return None
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def file_record(path: Path) -> dict[str, Any]:
    resolved = Path(absolute(path))
    try:
        stat = resolved.stat()
    except OSError as error:
        return {
            "path": str(resolved),
            "exists": False,
            "kind": error.__class__.__name__,
            "error": str(error),
            "sha256": None,
        }
    try:
        digest = sha256(resolved)
        read_error = None
    except OSError as error:
        digest = None
        read_error = str(error)
    return {
        "path": str(resolved),
        "exists": True,
        "regular_file": resolved.is_file(),
        "size": stat.st_size,
        "inode": stat.st_ino,
        "ctime_ns": stat.st_ctime_ns,
        "mtime_ns": stat.st_mtime_ns,
        "sha256": digest,
        "sha256_error": read_error,
    }


def output_record(path: Path) -> dict[str, Any]:
    resolved = Path(absolute(path))
    parent = resolved.parent
    try:
        parent_stat = parent.stat()
        parent_record: dict[str, Any] = {
            "path": str(parent),
            "exists": True,
            "directory": parent.is_dir(),
            "mode": oct(parent_stat.st_mode & 0o777),
            "inode": parent_stat.st_ino,
            "device": parent_stat.st_dev,
        }
    except OSError as error:
        parent_record = {
            "path": str(parent),
            "exists": False,
            "directory": False,
            "error": str(error),
        }
    record = file_record(resolved)
    record["requested_path"] = str(path.expanduser().absolute())
    record["parent"] = parent_record
    return record


def collect(args: argparse.Namespace) -> dict[str, Any]:
    receipt = file_record(args.receipt) if args.receipt else None
    return {
        "schema_version": SCHEMA_VERSION,
        "recorded_at_ns": time.time_ns(),
        "phase": args.phase,
        "exit_status": args.exit_status,
        "cwd": absolute(Path.cwd()),
        "source_identifier": args.source_id or source_identifier(),
        "binary": file_record(args.binary),
        "inputs": [file_record(Path("assets/fixtures/katana") / name)
                   for name in ("sample.md", "sample_basic.md")],
        "cargo_lock": file_record(args.cargo_lock),
        "receipt": receipt,
        "strace": (
            {**file_record(args.trace), "enabled": True}
            if args.trace_enabled
            else {"path": absolute(args.trace), "enabled": False, "exists": False, "sha256": None}
        ),
        "outputs": [output_record(path) for path in args.output_path],
    }


def stale_output_paths(before: list[dict], after: list[dict]) -> list[str]:
    previous = {item["path"]: item for item in before}
    stale = []
    for item in after:
        old = previous.pop(item["path"], None)
        if (old is None or not item.get("sha256") or not item.get("size")
                or all(item.get(key) == old.get(key)
                       for key in ("inode", "mtime_ns", "ctime_ns", "sha256"))):
            stale.append(item["path"])
    return stale + list(previous)


def append_record(path: Path, record: dict[str, Any]) -> None:
    path = Path(absolute(path))
    path.parent.mkdir(parents=True, exist_ok=True)
    if path.exists() and record["phase"] != "preflight":
        payload = json.loads(path.read_text(encoding="utf-8"))
        if not isinstance(payload, dict) or payload.get("schema_version") != SCHEMA_VERSION:
            raise ValueError("diagnostic file has an unsupported schema")
        events = payload.get("events")
        if not isinstance(events, list):
            raise ValueError("diagnostic file events are malformed")
    else:
        payload = {"schema_version": SCHEMA_VERSION, "events": []}
        events = payload["events"]
    stale = []
    changed = []
    trace_stale = False
    if record["phase"] == "exit" and events:
        changed = changed_inputs(events[0], record)
        record["missing_or_changed_inputs"] = changed
        old, trace = events[0].get("strace", {}), record.get("strace", {})
        if old.get("enabled") or trace.get("enabled"):
            # -ttt の絶対時刻を含むため、時刻属性の変更だけでは新しい記録と認めない。
            trace["fresh"] = bool(old.get("enabled") and trace.get("enabled")
                                  and trace.get("path") == old.get("path") and trace.get("size")
                                  and trace.get("sha256") and trace["sha256"] != old.get("sha256"))
            trace_stale = not trace["fresh"]
    if record["phase"] == "exit":
        if len(events) == 1 and events[0].get("phase") == "preflight":
            stale = stale_output_paths(events[0]["outputs"], record["outputs"])
            record["missing_or_stale_outputs"] = stale
        elif record["exit_status"] == 0:
            raise ValueError("missing sidebar preflight record")
    events.append(record)
    path.write_text(json.dumps(payload, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    if changed and record["exit_status"] == 0:
        raise ValueError(f"sidebar input was missing or changed: {changed}")
    if stale and record["exit_status"] == 0:
        raise ValueError(f"sidebar output was not refreshed: {stale}")
    if trace_stale and record["exit_status"] == 0:
        raise ValueError("sidebar strace was not refreshed")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--diagnostic", type=Path, required=True)
    parser.add_argument("--phase", choices=("preflight", "exit"), required=True)
    parser.add_argument("--exit-status", type=int, required=True)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--cargo-lock", type=Path, required=True)
    parser.add_argument("--trace", type=Path, required=True)
    parser.add_argument("--trace-enabled", action="store_true")
    parser.add_argument("--receipt", type=Path)
    parser.add_argument("--source-id", default=os.environ.get("GITHUB_SHA"))
    parser.add_argument("--output-path", action="append", type=Path, required=True)
    args = parser.parse_args(argv)
    try:
        append_record(args.diagnostic, collect(args))
    except (OSError, ValueError, json.JSONDecodeError) as error:
        print(f"sidebar diagnostics: {error}", file=os.sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
