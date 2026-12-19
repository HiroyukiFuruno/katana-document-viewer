#!/usr/bin/env python3
"""Verify the immutable inputs for an independent KatanA reference build.

This checks only the declared lockfile package entries and fixture bytes.  It
does not prove source-version causality, capture provenance, or build output.
"""

from __future__ import annotations

import argparse
import hashlib
import sys
import tomllib
from pathlib import Path
from typing import Any


PACKAGE_NAME = "katana-render-runtime"
LOCKFILES = (Path("Cargo.lock"), Path("scripts/screenshot/Cargo.lock"))
FIXTURE = Path("assets/fixtures/sample.md")
CRATES_IO_REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"


def _load_lock(path: Path) -> dict[str, Any]:
    try:
        with path.open("rb") as handle:
            value = tomllib.load(handle)
    except (OSError, tomllib.TOMLDecodeError) as error:
        raise ValueError(f"cannot read lockfile {path}: {error}") from error
    if not isinstance(value, dict):
        raise ValueError(f"malformed lockfile: {path}")
    return value


def _verify_lock(path: Path, expected_version: str) -> None:
    packages = _load_lock(path).get("package")
    if not isinstance(packages, list):
        raise ValueError(f"lockfile has no package table: {path}")
    matches = [package for package in packages
               if isinstance(package, dict) and package.get("name") == PACKAGE_NAME]
    if len(matches) != 1:
        raise ValueError(
            f"{path} must contain exactly one {PACKAGE_NAME} package, found {len(matches)}"
        )
    package = matches[0]
    if package.get("version") != expected_version:
        raise ValueError(
            f"{path} has {PACKAGE_NAME} {package.get('version')!r}, expected {expected_version!r}"
        )
    source = package.get("source")
    if source != CRATES_IO_REGISTRY:
        raise ValueError(f"{path} {PACKAGE_NAME} must come from crates.io registry")


def verify(source_root: Path, expected_version: str, expected_fixture_sha256: str) -> None:
    if not expected_version or not expected_fixture_sha256:
        raise ValueError("expected KRR version and fixture SHA256 must be non-empty")
    if len(expected_fixture_sha256) != 64 or any(
        character not in "0123456789abcdefABCDEF" for character in expected_fixture_sha256
    ):
        raise ValueError("fixture SHA256 must be 64 hexadecimal characters")
    root = source_root.resolve()
    for relative in LOCKFILES:
        path = root / relative
        if not path.is_file():
            raise ValueError(f"required lockfile is missing: {path}")
        _verify_lock(path, expected_version)
    fixture = root / FIXTURE
    if not fixture.is_file():
        raise ValueError(f"required fixture is missing: {fixture}")
    digest = hashlib.sha256(fixture.read_bytes()).hexdigest()
    if digest.lower() != expected_fixture_sha256.lower():
        raise ValueError(f"fixture SHA256 mismatch: expected {expected_fixture_sha256}, got {digest}")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source-root", type=Path, required=True)
    parser.add_argument("--krr-version", required=True)
    parser.add_argument("--fixture-sha256", required=True)
    try:
        args = parser.parse_args(argv)
        verify(args.source_root, args.krr_version, args.fixture_sha256)
    except (OSError, ValueError, tomllib.TOMLDecodeError) as error:
        print(f"katana reference input preflight: {error}", file=sys.stderr)
        return 1
    print("katana reference input preflight passed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
