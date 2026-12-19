#!/usr/bin/env python3
"""Build a fresh crates.io KDV consumer and verify its V8 link graph."""
from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from toml_compat import loads as toml_loads

ROOT = Path(__file__).resolve().parents[2]
TEMPLATE = ROOT / "tools/kdv-v8-registry-consumer"

if __package__:
    from .verify_registry_consumer_link_checks import *
    from .verify_registry_consumer_link_selftest import self_test as _self_test
else:
    sys.path.insert(0, os.path.dirname(__file__))
    from verify_registry_consumer_link_checks import *
    from verify_registry_consumer_link_selftest import self_test as _self_test


def run(command: list[str], *, cwd: Path, environment: dict[str, str]) -> str:
    merged_environment = os.environ.copy(); merged_environment.update(environment)
    completed = subprocess.run(command, cwd=cwd, env=merged_environment, check=False,
                               stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if completed.returncode != 0:
        raise RuntimeError(f"{' '.join(command)} failed:\n{completed.stdout}")
    return completed.stdout


def prepare_consumer(destination: Path, version: str) -> Path:
    consumer = destination / "consumer"
    shutil.copytree(TEMPLATE, consumer)
    shutil.copyfile(ROOT / "assets/fixtures/multi-format/representative.docx", consumer / "fixtures/representative.docx")
    manifest_path = consumer / "Cargo.toml"; manifest = manifest_path.read_text(encoding="utf-8")
    placeholder = 'katana-document-viewer = "__KDV_VERSION__"'; replacement = f'katana-document-viewer = "={version}"'
    if manifest.count(placeholder) != 1:
        raise RuntimeError("registry consumer template must contain one KDV version placeholder")
    manifest_path.write_text(manifest.replace(placeholder, replacement), encoding="utf-8")
    return consumer


def validate(version: str) -> list[str]:
    if VERSION_RE.fullmatch(version) is None:
        return [f"invalid published KDV version: {version}"]
    with tempfile.TemporaryDirectory(prefix="kdv-v8-registry-consumer-") as directory:
        temporary = Path(directory); consumer = prepare_consumer(temporary, version); manifest_path = consumer / "Cargo.toml"
        errors = manifest_errors(manifest_path, version)
        if errors:
            return errors
        environment = {"CARGO_TARGET_DIR": str(temporary / "target")}
        run(["cargo", "generate-lockfile", "--manifest-path", str(manifest_path)], cwd=consumer, environment=environment)
        metadata = json.loads(run(["cargo", "metadata", "--manifest-path", str(manifest_path), "--locked", "--format-version=1"], cwd=consumer, environment=environment))
        errors.extend(package_errors(metadata, version)); errors.extend(private_v8_errors(metadata))
        if errors:
            return errors
        run(["cargo", "build", "--manifest-path", str(manifest_path), "--locked"], cwd=consumer, environment=environment)
        for mode in ("cold", "restart"):
            output = run(["cargo", "run", "--manifest-path", str(manifest_path), "--locked", "--", mode], cwd=consumer, environment={**environment, "DEBUG": "true"})
            errors.extend(office_conversion_marker_errors(output, mode))
        if errors:
            return errors
        duplicates = run(["cargo", "tree", "--manifest-path", str(manifest_path), "--locked", "--edges", "normal", "-d"], cwd=consumer, environment=environment)
        return tree_errors(duplicates, "")


def self_test() -> None:
    _self_test(prepare_consumer)


def main() -> int:
    parser = argparse.ArgumentParser(); parser.add_argument("version", nargs="?"); parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test(); print("registry consumer link self-test passed"); return 0
    if args.version is None:
        parser.error("version is required unless --self-test is used")
    try:
        errors = validate(args.version)
    except RuntimeError as error:
        print(f"registry consumer link failed: {error}"); return 1
    if errors:
        for error in errors:
            print(f"registry consumer link failed: {error}")
        return 1
    print(f"registry consumer link passed: katana-document-viewer {args.version}"); return 0


if __name__ == "__main__":
    raise SystemExit(main())
