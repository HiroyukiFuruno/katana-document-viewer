#!/usr/bin/env python3
"""Measure the effective footprint and cross-root duplicate bytes."""

import argparse
import hashlib
import json
import os
import stat
from pathlib import Path

BLOCK_SIZE = 512
DEFAULT_MIN_SIZE = 64 * 1024


class ChangedFile(RuntimeError):
    """測定区間にメタデータまたは内容が更新された。"""


def _snapshot(info) -> dict:
    return {
        "dev": info.st_dev, "ino": info.st_ino, "size": info.st_size,
        "mtime_ns": info.st_mtime_ns, "ctime_ns": info.st_ctime_ns, "blocks": info.st_blocks,
    }


def _file_record(path: Path, include_hash: bool = False, expected: dict | None = None) -> dict:
    before = path.stat(follow_symlinks=False)
    if not stat.S_ISREG(before.st_mode):
        raise RuntimeError(f"file changed while scanning: {path}")
    snapshot = _snapshot(before)
    if expected is not None:
        changed = [key for key, value in snapshot.items() if expected[key] != value]
        if changed:
            raise ChangedFile(f"file changed before hashing: {path} {changed}")
    digest = None
    if include_hash:
        digest = hashlib.sha256()
        with os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK), "rb") as stream:
            if _snapshot(os.fstat(stream.fileno())) != snapshot:
                raise ChangedFile(f"file changed while opening: {path}")
            for chunk in iter(lambda: stream.read(1024 * 1024), b""):
                digest.update(chunk)
    after = path.stat(follow_symlinks=False)
    if snapshot != _snapshot(after):
        raise ChangedFile(f"file changed while hashing: {path}")
    return {
        **snapshot, "path": str(path),
        "allocated": before.st_blocks * BLOCK_SIZE,
        "hash": digest.hexdigest() if digest else None,
    }


def stable_hash(item: dict, cache: dict) -> int:
    path = Path(item["path"])
    # 差し替えやサイズ変更は候補の組合せが変わるので、ファイル単位の再測定はしない。
    for attempt in range(3):
        try:
            fresh = _file_record(path)
            if any(fresh[key] != item[key] for key in ("dev", "ino", "size")):
                raise RuntimeError(f"output identity or size changed: {path}")
            key = tuple(fresh[k] for k in ("dev", "ino", "size", "mtime_ns", "ctime_ns", "blocks"))
            if key not in cache:
                cache[key] = _file_record(path, include_hash=True, expected=fresh)["hash"]
            renewed = int(any(fresh[k] != item[k] for k in ("mtime_ns", "ctime_ns", "blocks")))
            item.update(fresh, hash=cache[key])
            return attempt + renewed
        except ChangedFile:
            if attempt == 2:
                raise
    raise RuntimeError(f"unstable output: {path}")


def _scan(root: Path) -> list[dict]:
    if root.is_symlink() or not root.exists():
        return []
    if not root.is_dir():
        raise RuntimeError(f"root is not a directory: {root}")
    records = []
    stack = [root]
    while stack:
        current = stack.pop()
        with os.scandir(current) as entries:
            for entry in entries:
                if entry.is_symlink():
                    continue
                if entry.is_dir(follow_symlinks=False):
                    stack.append(Path(entry.path))
                elif entry.is_file(follow_symlinks=False):
                    records.append(_file_record(Path(entry.path)))
    return records


def _root_summary(records: list[dict], root: Path) -> dict:
    unique = {}
    for record in records:
        unique.setdefault((record["dev"], record["ino"]), record)
    return {
        "path": str(root),
        "file_count": len(records),
        "logical_bytes": sum(item["size"] for item in records),
        "effective_bytes": sum(item["allocated"] for item in unique.values()),
    }


def measure(left: Path, right: Path, min_size: int = DEFAULT_MIN_SIZE, *, cache=None) -> dict:
    if min_size < 0:
        raise ValueError("min-size must be non-negative")
    left_records = _scan(left)
    right_records = _scan(right)
    left_unique = {(item["dev"], item["ino"]): item for item in left_records}
    right_unique = {(item["dev"], item["ino"]): item for item in right_records}
    shared_inodes = left_unique.keys() & right_unique.keys()
    left_candidates = [item for item in left_unique.values()
                       if item["allocated"] >= min_size and (item["dev"], item["ino"]) not in shared_inodes]
    right_candidates = [item for item in right_unique.values()
                        if item["allocated"] >= min_size and (item["dev"], item["ino"]) not in shared_inodes]
    common_sizes = {item["size"] for item in left_candidates} & {item["size"] for item in right_candidates}
    left_candidates = [item for item in left_candidates if item["size"] in common_sizes]
    right_candidates = [item for item in right_candidates if item["size"] in common_sizes]
    hashes = {} if cache is None else cache
    refreshed = sum(stable_hash(item, hashes) for item in left_candidates + right_candidates)
    left_groups = {}
    right_groups = {}
    for item in left_candidates:
        if item["allocated"] >= min_size:
            left_groups.setdefault((item["size"], item["hash"]), []).append(item)
    for item in right_candidates:
        if item["allocated"] >= min_size:
            right_groups.setdefault((item["size"], item["hash"]), []).append(item)
    pairs = []
    for key in sorted(left_groups):
        available = sorted(right_groups.get(key, []), key=lambda item: item["path"])
        for left_item in sorted(left_groups[key], key=lambda item: item["path"]):
            match = next((item for item in available
                          if (item["dev"], item["ino"]) != (left_item["dev"], left_item["ino"])), None)
            if match is None:
                continue
            available.remove(match)
            pairs.append({"left": left_item["path"], "right": match["path"],
                          "bytes": min(left_item["allocated"], match["allocated"]), "sha256": key[1]})
    left_summary = _root_summary(left_records, left)
    right_summary = _root_summary(right_records, right)
    all_unique = {}
    for item in left_records + right_records:
        all_unique.setdefault((item["dev"], item["ino"]), item)
    return {
        "left": left_summary,
        "right": right_summary,
        "roots": [left_summary, right_summary],
        "total": {"logical_bytes": left_summary["logical_bytes"] + right_summary["logical_bytes"],
                  "effective_bytes": sum(item["allocated"] for item in all_unique.values())},
        "duplicate_bytes": sum(item["bytes"] for item in pairs),
        "duplicate_pairs": pairs,
        "min_duplicate_size": min_size,
        "refreshed_measurements": refreshed,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("left", type=Path)
    parser.add_argument("right", type=Path)
    parser.add_argument("--min-size", type=int, default=DEFAULT_MIN_SIZE)
    args = parser.parse_args()
    try:
        result = measure(args.left, args.right, args.min_size)
    except (OSError, RuntimeError, ValueError) as error:
        parser.error(str(error))
    print(json.dumps(result, ensure_ascii=False, sort_keys=True))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
