"""Bounded Git plumbing used by the implementation length guard."""

from __future__ import annotations

from pathlib import Path
import subprocess


def git_paths(root: Path, command: list[str]) -> list[Path]:
    result = subprocess.run(command, cwd=root, check=True, capture_output=True)
    return [root / item.decode("utf-8") for item in result.stdout.split(b"\0") if item]


def tracked(root: Path) -> list[Path]:
    return git_paths(root, ["git", "ls-files", "-z"])


def diff_paths(root: Path, command: list[str]) -> list[str]:
    result = subprocess.run(command, cwd=root, check=True, capture_output=True)
    fields = [item.decode("utf-8") for item in result.stdout.split(b"\0") if item]
    paths: list[str] = []
    index = 0
    while index < len(fields):
        status = fields[index]
        index += 1
        if index >= len(fields):
            raise ValueError("malformed NUL-delimited git diff output")
        paths.append(fields[index])
        index += 1
        if status.startswith(("R", "C")):
            if index >= len(fields):
                raise ValueError("malformed rename entry in git diff output")
            paths.append(fields[index])
            index += 1
    return paths


def safe_paths(root: Path, candidates: list[Path]) -> list[Path]:
    resolved = set()
    for candidate in candidates:
        if candidate.is_symlink():
            raise ValueError(f"symlink path is not accepted: {candidate}")
        path = candidate.resolve(strict=False)
        if not path.is_relative_to(root):
            raise ValueError(f"path is outside checkout: {candidate}")
        resolved.add(path)
    return sorted(resolved)


def _batch_blobs(root: Path, oids: list[str]) -> dict[str, bytes]:
    if not oids:
        return {}
    request = "".join(f"{oid}\n" for oid in dict.fromkeys(oids)).encode()
    result = subprocess.run(
        ["git", "cat-file", "--batch"],
        cwd=root,
        input=request,
        check=True,
        capture_output=True,
    )
    output = result.stdout
    offset = 0
    blobs: dict[str, bytes] = {}
    for oid in dict.fromkeys(oids):
        end = output.find(b"\n", offset)
        if end < 0:
            raise ValueError("malformed git cat-file batch header")
        header = output[offset:end].split()
        if len(header) != 3 or header[0].decode() != oid or header[1] != b"blob":
            raise ValueError("git index entry is not a blob")
        try:
            size = int(header[2])
        except ValueError as error:
            raise ValueError("malformed git cat-file batch size") from error
        start = end + 1
        finish = start + size
        if finish >= len(output) or output[finish:finish + 1] != b"\n":
            raise ValueError("truncated git cat-file batch response")
        blobs[oid] = output[start:finish]
        offset = finish + 1
    return blobs


def index_blobs(root: Path, paths: list[Path]) -> dict[Path, bytes]:
    relative = {path.relative_to(root).as_posix(): path for path in paths}
    command = ["git", "ls-files", "--stage", "-z"]
    if relative:
        command.extend(["--", *relative])
    result = subprocess.run(
        command,
        cwd=root,
        check=True,
        capture_output=True,
    )
    entries: dict[str, tuple[str, str]] = {}
    for raw in result.stdout.split(b"\0"):
        if not raw:
            continue
        try:
            metadata, encoded_path = raw.split(b"\t", 1)
            mode, oid, stage = metadata.decode().split()
            name = encoded_path.decode("utf-8")
        except (UnicodeDecodeError, ValueError) as error:
            raise ValueError("malformed git ls-files --stage output") from error
        if name not in relative:
            continue
        if stage != "0":
            raise ValueError(f"unmerged index entry: {name}")
        if mode == "120000":
            raise ValueError(f"symlink index entry is not accepted: {name}")
        if name in entries:
            raise ValueError(f"duplicate index entry: {name}")
        entries[name] = (oid, mode)
    blobs = _batch_blobs(root, [entry[0] for entry in entries.values()])
    return {relative[name]: blobs[oid] for name, (oid, _mode) in entries.items()}
