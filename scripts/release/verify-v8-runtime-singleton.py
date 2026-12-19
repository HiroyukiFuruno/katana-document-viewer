#!/usr/bin/env python3
"""Verify that KDV and KRR resolve and link exactly one V8 runtime."""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path
from unittest.mock import patch


ROOT = Path(__file__).resolve().parents[2]
EXPECTED_V8_VERSION = "152.2.0"
ROOT_V8_LINE = re.compile(r"^v8 v(?P<version>[^\s]+)", re.MULTILINE)


def run(command: list[str]) -> str:
    completed = subprocess.run(
        command,
        cwd=ROOT,
        check=False,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    if completed.returncode != 0:
        joined = " ".join(command)
        raise RuntimeError(f"{joined} failed:\n{completed.stdout}{completed.stderr}")
    return completed.stdout


def duplicate_v8_versions(tree: str) -> list[str]:
    """Read only duplicate-root sections; nested tree lines are not duplicates."""
    return ROOT_V8_LINE.findall(tree)


def inverse_v8_versions(tree: str) -> list[str]:
    return ROOT_V8_LINE.findall(tree)


def validation_errors(*, include_link: bool = True) -> list[str]:
    duplicates = run(
        [
            "cargo",
            "tree",
            "-p",
            "katana-document-viewer",
            "--locked",
            "--edges",
            "normal",
            "-d",
        ]
    )
    duplicate_versions = duplicate_v8_versions(duplicates)
    errors: list[str] = []
    if duplicate_versions:
        errors.append(
            "cargo tree -d found duplicate v8 versions: "
            + ", ".join(duplicate_versions)
        )

    metadata = json.loads(run(["cargo", "metadata", "--locked", "--format-version", "1"]))
    packages = metadata["packages"]
    if any(package["name"] == "v8" for package in packages):
        errors.append("a separate v8 crate must not coexist with KRR private V8.")
    matches = [package for package in packages if package["name"] == "katana-render-runtime"]
    if len(matches) != 1:
        errors.append("exactly one KRR package is required.")
    else:
        package = matches[0]
        root = Path(package["manifest_path"]).parent
        provenance = __import__("json").loads((root / "vendor/private-v8/PROVENANCE.json").read_text())
        if package["source"] != "registry+https://github.com/rust-lang/crates.io-index" or provenance.get("version") != EXPECTED_V8_VERSION:
            errors.append("KRR must supply the expected private V8 from the registry.")
        if "vendor/private-v8/build.rs" not in (root / "build.rs").read_text():
            errors.append("KRR private V8 build integration is missing.")
    if errors:
        return errors

    if include_link:
        run(
            [
                "cargo",
                "test",
                "-p",
                "katana-document-viewer",
                "--test",
                "v8_runtime_link_contract",
                "--locked",
                "--",
                "--test-threads=1",
            ]
        )
    return []


def self_test() -> None:
    assert duplicate_v8_versions("katana-document-viewer v0.5.6\n└── v8 v152.2.0\n") == []
    assert duplicate_v8_versions("v8 v150.0.0\n└── package\n") == ["150.0.0"]
    assert inverse_v8_versions("v8 v152.2.0\n├── katana-document-viewer v0.5.6\n") == [
        EXPECTED_V8_VERSION
    ]
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        private_v8 = root / "vendor/private-v8"
        private_v8.mkdir(parents=True)
        (private_v8 / "PROVENANCE.json").write_text(json.dumps({"version": EXPECTED_V8_VERSION}))
        (root / "build.rs").write_text("vendor/private-v8/build.rs")
        metadata = json.dumps({"packages": [{"name": "katana-render-runtime", "manifest_path": str(root / "Cargo.toml"), "source": "registry+https://github.com/rust-lang/crates.io-index"}]})
        with patch(__name__ + ".run", side_effect=["", metadata]) as execute:
            assert not validation_errors(include_link=False)
            assert execute.call_count == 2
        with patch(__name__ + ".run", side_effect=["", metadata, ""]) as execute:
            assert not validation_errors()
            assert execute.call_args.args[0][:2] == ["cargo", "test"]
    output = run([sys.executable, "-c", "import sys; print('{}'); print('download diagnostic', file=sys.stderr)"])
    assert json.loads(output) == {}
    try:
        run([sys.executable, "-c", "import sys; print('stdout evidence'); print('stderr evidence', file=sys.stderr); sys.exit(2)"])
    except RuntimeError as error:
        assert "stdout evidence" in str(error) and "stderr evidence" in str(error)
    else:
        raise AssertionError("failed subprocess must retain diagnostics")


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument(
        "--metadata-only", action="store_true",
        help="check dependency metadata only; skip the Rust link test (not a release gate)",
    )
    args = parser.parse_args()
    if args.self_test:
        self_test()
        print("V8 runtime singleton self-test passed")
        return 0
    try:
        errors = validation_errors(include_link=not args.metadata_only)
    except RuntimeError as error:
        print(f"V8 runtime singleton check failed: {error}")
        return 1
    if errors:
        for error in errors:
            print(f"V8 runtime singleton check failed: {error}")
        return 1
    suffix = " (metadata only; link test not run)" if args.metadata_only else ""
    print(f"V8 runtime singleton check passed: v8 {EXPECTED_V8_VERSION}{suffix}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
