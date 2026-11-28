#!/usr/bin/env python3
"""Remove the regenerable target directory when it exceeds two builds."""

import os
from pathlib import Path
import shutil
import subprocess
import sys

MAX_BYTES = 40 * 1024**3
BUILD_COMMANDS = {"bench", "build", "check", "clippy", "doc", "install", "llvm-cov", "package", "publish", "run", "semver-checks", "test"}


def target_size(target: Path) -> int:
    return sum(
        (Path(directory) / name).stat().st_size
        for directory, _, files in os.walk(target)
        for name in files
        if not (Path(directory) / name).is_symlink()
    )


def run(root: Path, command: list[str]) -> int:
    target = root / "target"
    if len(command) > 1 and command[1] in BUILD_COMMANDS and target_size(target) > MAX_BYTES:
        shutil.rmtree(target)
    return subprocess.call(command)


def main() -> int:
    command = sys.argv[1:]
    if command[:1] == ["--"]:
        command = command[1:]
    return run(Path(__file__).resolve().parents[2], command)


if __name__ == "__main__":
    raise SystemExit(main())
