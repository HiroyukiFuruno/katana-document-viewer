from __future__ import annotations
import json
import os
import subprocess
import tempfile
import tomllib
from contextlib import nullcontext
from pathlib import Path
from guard_build_cache_common import FLAG_OPTIONS, SOURCE_TEMPLATES, VALUE_OPTIONS
from guard_build_cache_session import record_output


def reject_source_dependent_git_build_dir(environment: dict[str, str], configurations: list[str], cwd: Path) -> None:
    def inspect(config: dict, base: Path, seen: set[Path]) -> str | None:
        build = config.get("build", {})
        value = None
        includes = config.get("include", [])
        if not isinstance(includes, list):
            raise ValueError("cannot safely inspect Cargo config includes")
        for entry in includes:
            optional = isinstance(entry, dict) and entry.get("optional") is True
            name = entry.get("path") if isinstance(entry, dict) else entry
            if not isinstance(name, str):
                raise ValueError("cannot safely inspect Cargo config include")
            included = inspect_file((base / name).expanduser(), seen, optional)
            if included is not None:
                value = included
        configured = build.get("build-dir") if isinstance(build, dict) else None
        return configured if isinstance(configured, str) else value

    def inspect_file(path: Path, seen: set[Path], optional: bool = False) -> str | None:
        path = path.resolve()
        if path in seen:
            raise ValueError("cyclic Cargo config include")
        if optional and not path.exists():
            return None
        return inspect(tomllib.loads(path.read_text(encoding="utf-8")), path.parent, seen | {path})

    value = None
    home = Path(environment.get("CARGO_HOME", str(Path.home() / ".cargo")))
    legacy = home / "config"
    modern = home / "config.toml"
    selected = legacy if legacy.exists() else modern
    if selected.exists():
        value = inspect_file(selected, set())
    if "CARGO_BUILD_BUILD_DIR" in environment:
        value = environment["CARGO_BUILD_BUILD_DIR"]
    for item in configurations:
        path = cwd / item
        if "=" not in item or path.is_file():
            configured = inspect_file(path, set())
        else:
            configured = inspect(tomllib.loads(item), cwd, set())
        if configured is not None:
            value = configured
    if value is not None and any(token in value for token in SOURCE_TEMPLATES):
        raise ValueError("Git install build-dir depends on its source workspace; use a fixed build-dir so its capacity can be checked")


def output_directories(command: list[str]) -> list[Path]:
    options: list[str] = []
    global_options: list[str] = []
    toolchain: list[str] = []
    environment = os.environ.copy()
    arguments = iter(command[1:])
    install_source = None
    git_install = False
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
        elif install and argument == "--git":
            git_install = True
            next(arguments)
        elif install and argument.startswith("--git="):
            git_install = True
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
        for name in ("CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "CARGO_BUILD_BUILD_DIR"):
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
        configurations = []
        remaining_options = iter(options)
        for option in remaining_options:
            if option == "--config":
                value = next(remaining_options)
            elif option.startswith("--config="):
                value = option.removeprefix("--config=")
            else:
                normalized_options.append(option)
                continue
            configurations.append(value)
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
        if git_install:
            reject_source_dependent_git_build_dir(environment, configurations, effective_cwd)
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
    record_output(command, metadata)
    directories = sorted({Path(metadata[key]).resolve() for key in ("target_directory", "build_directory") if metadata.get(key)}, key=lambda path: len(path.parts))
    return [path for index, path in enumerate(directories) if not any(parent in path.parents for parent in directories[:index])]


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
