#!/usr/bin/env python3
"""Check Cargo output capacity without deleting potentially active builds."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib
from contextlib import nullcontext

MAX_BYTES = 40 * 1024**3
BUILD_COMMANDS = {"bench", "build", "check", "clippy", "doc", "install", "llvm-cov", "package", "publish", "run", "semver-checks", "test"}
VALUE_OPTIONS = {"--config", "--manifest-path", "--target-dir", "--color", "-C", "-Z"}
FLAG_OPTIONS = {"--locked", "--offline", "--frozen"}


def output_directories(command: list[str]) -> list[Path]:
    options: list[str] = []
    global_options: list[str] = []
    toolchain: list[str] = []
    environment = os.environ.copy()
    arguments = iter(command[1:])
    install_source = None
    install = cargo_subcommand(command) == "install"
    effective_cwd = Path.cwd()
    for argument in arguments:
        if argument == "--":
            break
        if argument == "--target-dir":
            environment["CARGO_TARGET_DIR"] = next(arguments)
        elif argument.startswith("--target-dir="):
            environment["CARGO_TARGET_DIR"] = argument.split("=", 1)[1]
        elif install and argument == "--path":
            install_source = Path(next(arguments))
        elif install and argument.startswith("--path="):
            install_source = Path(argument.split("=", 1)[1])
        elif argument == "-C":
            directory = next(arguments)
            global_options.extend((argument, directory))
            effective_cwd = (effective_cwd / directory).resolve()
        elif argument.startswith("-C"):
            global_options.append(argument)
            effective_cwd = (effective_cwd / argument[2:].removeprefix("=")).resolve()
        elif argument == "-Z":
            global_options.extend((argument, next(arguments)))
        elif argument.startswith("-Z"):
            global_options.append(argument)
        elif argument in VALUE_OPTIONS:
            options.extend((argument, next(arguments)))
        elif argument in FLAG_OPTIONS or any(argument.startswith(option + "=") for option in VALUE_OPTIONS):
            options.append(argument)
        elif argument.startswith("+"):
            toolchain.append(argument)
    path_install = install_source is not None
    metadata_cwd = None
    if install:
        for name in ("CARGO_HOME", "RUSTUP_HOME"):
            if name in environment and not Path(environment[name]).is_absolute():
                environment[name] = str((Path.cwd() / environment[name]).resolve())
        for name in ("CARGO_TARGET_DIR", "CARGO_BUILD_BUILD_DIR"):
            if name in environment and not Path(environment[name]).is_absolute():
                value = environment[name]
                if name != "CARGO_BUILD_BUILD_DIR" or not value.startswith(("{workspace-root}", "{cargo-cache-home}")):
                    path = effective_cwd / value
                    environment[name] = str(path if name == "CARGO_BUILD_BUILD_DIR" and "{" in value else path.resolve())
        filtered_globals = []
        remaining = iter(global_options)
        for option in remaining:
            if option == "-C":
                next(remaining)
            elif not option.startswith("-C"):
                filtered_globals.append(option)
        global_options = filtered_globals
        normalized_options = []
        remaining_options = iter(options)
        for option in remaining_options:
            if option == "--config":
                value = next(remaining_options)
            elif option.startswith("--config="):
                value = option.removeprefix("--config=")
            else:
                normalized_options.append(option)
                continue
            if "=" not in value or (effective_cwd / value).is_file():
                normalized_options.extend(("--config", str((effective_cwd / value).resolve())))
                continue
            normalized_options.extend(("--config", value))
            config = tomllib.loads(value)
            for key in ("target-dir", "build-dir"):
                path = config.get("build", {}).get(key)
                if (isinstance(path, str) and not Path(path).is_absolute()
                        and not (key == "build-dir" and path.startswith(("{workspace-root}", "{cargo-cache-home}")))):
                    candidate = effective_cwd / path
                    absolute = str(candidate if key == "build-dir" and "{" in path else candidate.resolve())
                    normalized_options.extend(("--config", f"build.{key}={json.dumps(absolute)}"))
        options = normalized_options
        if path_install:
            metadata_cwd = (effective_cwd / install_source).resolve()
    with tempfile.TemporaryDirectory(prefix="kdv-install-metadata-") if install and install_source is None else nullcontext() as temporary:
        if temporary is not None:
            install_source = Path(temporary)
            metadata_cwd = install_source
            (install_source / "src").mkdir()
            (install_source / "src" / "lib.rs").write_text("", encoding="utf-8")
            (install_source / "Cargo.toml").write_text('[package]\nname = "kdv_install_metadata"\nversion = "0.0.0"\nedition = "2021"\n', encoding="utf-8")
            (install_source / "Cargo.lock").write_text('version = 4\n\n[[package]]\nname = "kdv_install_metadata"\nversion = "0.0.0"\n', encoding="utf-8")
        if install_source is not None:
            options.extend(("--manifest-path", str((effective_cwd / install_source).resolve() / "Cargo.toml")))
        result = subprocess.run([command[0], *toolchain, *global_options, "metadata", *options, "--no-deps", "--format-version=1"], env=environment, cwd=metadata_cwd, check=True, capture_output=True, text=True, encoding="utf-8")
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


def cargo_subcommand(command: list[str]) -> str | None:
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
    return subcommand


def run(command: list[str]) -> int:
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


if __name__ == "__main__":
    raise SystemExit(main())
