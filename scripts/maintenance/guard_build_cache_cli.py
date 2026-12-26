from __future__ import annotations
import subprocess
import sys
from guard_build_cache_common import BUILD_COMMANDS, MAX_BYTES
from guard_build_cache_capacity import target_size
from guard_build_cache_session import borrowing_output
from guard_build_cache_cache_policy import (
    cargo_subcommand, output_directories, reject_source_dependent_git_build_dir,
)

__all__ = ["main", "run", "output_directories", "reject_source_dependent_git_build_dir", "target_size"]


def run(command: list[str]) -> int:
    with borrowing_output():
        return run_under_lease(command)


def run_under_lease(command: list[str]) -> int:
    if cargo_subcommand(command) in BUILD_COMMANDS:
        try:
            directories = output_directories(command)
            seen: set[tuple[int, int]] = set()
            size = sum(target_size(path, seen) for path in directories)
        except (OSError, ValueError, KeyError, StopIteration, subprocess.CalledProcessError) as error:
            print(f"Cannot determine Cargo build output capacity: {error}", file=sys.stderr)
            return 1
        if size > MAX_BYTES:
            print(f"Cargo build output exceeds 40 GiB ({size} bytes): {', '.join(map(str, directories))}. Stop builds before cleaning the output.", file=sys.stderr)
            return 1
    return subprocess.call(command)


def main() -> int:
    command = sys.argv[1:]
    if command[:1] == ["--"]:
        command = command[1:]
    return run(command)
