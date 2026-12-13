#!/usr/bin/env python3
"""Check Cargo output capacity without deleting potentially active builds."""

import json
import os
from pathlib import Path
import subprocess
import sys

MAX_BYTES = 40 * 1024**3
BUILD_COMMANDS = {"bench", "build", "check", "clippy", "doc", "install", "llvm-cov", "package", "publish", "run", "semver-checks", "test"}
VALUE_OPTIONS = {"--config", "--manifest-path", "--target-dir", "--color", "-C", "-Z"}
FLAG_OPTIONS = {"--locked", "--offline", "--frozen"}


def output_directories(command: list[str]) -> list[Path]:
    options: list[str] = []
    toolchain: list[str] = []
    environment = os.environ.copy()
    arguments = iter(command[1:])
    for argument in arguments:
        if argument == "--":
            break
        if argument == "--target-dir":
            environment["CARGO_TARGET_DIR"] = next(arguments)
        elif argument.startswith("--target-dir="):
            environment["CARGO_TARGET_DIR"] = argument.split("=", 1)[1]
        elif argument in VALUE_OPTIONS:
            options.extend((argument, next(arguments)))
        elif argument in FLAG_OPTIONS or any(argument.startswith(option + "=") for option in VALUE_OPTIONS):
            options.append(argument)
        elif argument.startswith("+"):
            toolchain.append(argument)
        elif argument.startswith(("-C", "-Z")):
            options.append(argument)
    result = subprocess.run([command[0], *toolchain, "metadata", *options, "--no-deps", "--format-version=1"], env=environment, check=True, capture_output=True, text=True, encoding="utf-8")
    metadata = json.loads(result.stdout)
    directories = sorted({Path(metadata[key]).resolve() for key in ("target_directory", "build_directory") if metadata.get(key)}, key=lambda path: len(path.parts))
    return [path for index, path in enumerate(directories) if not any(parent in path.parents for parent in directories[:index])]


def target_size(target: Path, seen: set[tuple[int, int]]) -> int:
    if not target.exists():
        return 0
    size = 0
    def raise_error(error: OSError) -> None:
        raise error

    for directory, _, files in os.walk(target, onerror=raise_error):
        for name in files:
            path = Path(directory) / name
            try:
                if not path.is_symlink():
                    stat = path.stat()
                    identity = (stat.st_dev, stat.st_ino)
                    if stat.st_ino == 0 or identity not in seen:
                        size += stat.st_size
                        if stat.st_ino != 0:
                            seen.add(identity)
            except FileNotFoundError:
                continue
    return size


def run(command: list[str]) -> int:
    arguments = iter(command[1:])
    subcommand = None
    for argument in arguments:
        if argument == "--":
            break
        if argument in VALUE_OPTIONS:
            next(arguments, None)
        elif not argument.startswith(("-", "+")):
            subcommand = argument
            break
    if subcommand in BUILD_COMMANDS:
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


if __name__ == "__main__":
    raise SystemExit(main())
