#!/usr/bin/env python3
"""Stage source-bound acceptance binaries below target/acceptance.

This preserves bytes and source mtimes; it does not prove build causality or
that the caller's binary list covers unknown dependencies.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import shutil
import sys
from pathlib import Path


def digest(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def load_begin_ns(path: Path) -> int:
    try:
        receipt = json.loads(path.read_text(encoding="utf-8"))
        if receipt.get("state") != "begun":
            raise ValueError("contract receipt must be in begun state")
        begin_ns = receipt["provenance"]["begin_ns"]
    except (OSError, KeyError, TypeError, AttributeError, json.JSONDecodeError) as error:
        raise ValueError(f"malformed contract receipt: {error}") from error
    if not isinstance(begin_ns, int) or begin_ns <= 0:
        raise ValueError("malformed contract receipt begin_ns")
    return begin_ns


def stable_stat(path: Path) -> tuple[str, int, int, int]:
    before = path.stat()
    value = digest(path)
    after = path.stat()
    if (before.st_ino, before.st_size, before.st_mtime_ns) != (after.st_ino, after.st_size, after.st_mtime_ns):
        raise ValueError(f"binary changed while reading: {path}")
    return value, after.st_ino, after.st_size, after.st_mtime_ns


def candidates(
    explicit: list[str],
    patterns: list[str],
    begin_ns: int,
    alternatives: list[str] | None = None,
) -> list[Path]:
    import glob

    values = []
    for value in explicit:
        path = Path(value)
        if not path.is_file() or path.is_symlink() or not path.stat().st_mode & 0o111:
            raise ValueError(f"binary is missing or not executable: {path}")
        if path.stat().st_mtime_ns <= begin_ns:
            raise ValueError(f"binary is older than receipt begin: {path}")
        values.append(path)
    for pattern in patterns:
        matches = []
        for value in sorted(glob.glob(pattern, recursive=True)):
            path = Path(value)
            if path.is_file() and not path.is_symlink() and path.stat().st_mode & 0o111 and path.stat().st_mtime_ns > begin_ns:
                matches.append(path)
        if not matches:
            raise ValueError(f"binary glob has no new executable candidates: {pattern}")
        values.extend(matches)
    alternative_values = []
    for pattern in alternatives or []:
        for value in sorted(glob.glob(pattern, recursive=True)):
            path = Path(value)
            if path.is_file() and not path.is_symlink() and path.stat().st_mode & 0o111 and path.stat().st_mtime_ns > begin_ns:
                alternative_values.append(path)
    if alternatives and not alternative_values:
        joined = ", ".join(alternatives)
        raise ValueError(f"alternative binary globs have no new executable candidates: {joined}")
    values.extend(alternative_values)
    if not values:
        raise ValueError("at least one binary or binary glob is required")
    result: list[Path] = []
    for path in values:
        result.append(path.resolve())
    if len(set(result)) != len(result):
        raise ValueError("binary inputs contain duplicates")
    return sorted(result)


def stage(
    receipt: Path,
    explicit: list[str],
    patterns: list[str],
    output: Path,
    alternatives: list[str] | None = None,
) -> list[Path]:
    begin_ns = load_begin_ns(receipt)
    output = output.resolve()
    if "target" not in output.parts or "acceptance" not in output.parts:
        raise ValueError("output must be below target/acceptance")
    output.mkdir(parents=True, exist_ok=True)
    inputs = candidates(explicit, patterns, begin_ns, alternatives)
    chosen: dict[str, Path] = {}
    for path in inputs:
        name = path.name
        if name in chosen:
            suffix = path.suffix
            stem = path.name[: -len(suffix)] if suffix else path.name
            name = f"{stem}-{digest(path)[:12]}{suffix}"
        if name in chosen:
            raise ValueError(f"deterministic output collision: {name}")
        chosen[name] = path
    staged: list[Path] = []
    for name, source in chosen.items():
        destination = output / name
        source_digest, _, _, source_mtime = stable_stat(source)
        shutil.copy2(source, destination)
        destination_digest = digest(destination)
        if source_digest != destination_digest or destination.stat().st_mtime_ns != source_mtime:
            raise ValueError(f"staged binary verification failed: {destination}")
        staged.append(destination)
    return staged


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--receipt", type=Path, required=True)
    parser.add_argument("--binary", action="append", default=[])
    parser.add_argument("--binary-glob", action="append", default=[])
    parser.add_argument("--binary-glob-alternative", action="append", default=[])
    parser.add_argument("--output-dir", type=Path, required=True)
    args = parser.parse_args(argv)
    try:
        for path in stage(args.receipt, args.binary, args.binary_glob, args.output_dir, args.binary_glob_alternative):
            print(path)
    except (OSError, ValueError) as error:
        print(f"stage acceptance binaries: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
