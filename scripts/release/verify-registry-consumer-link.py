#!/usr/bin/env python3
"""Build a fresh crates.io KDV consumer and verify its V8 link graph."""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

from toml_compat import loads as toml_loads


ROOT = Path(__file__).resolve().parents[2]
TEMPLATE = ROOT / "tools/kdv-v8-registry-consumer"
REGISTRY_SOURCE = "registry+https://github.com/rust-lang/crates.io-index"
EXPECTED_V8_VERSION = "152.2.0"


def locked_registry_version(name: str, lock_path: Path | None = None) -> str:
    lock = toml_loads((lock_path or ROOT / "Cargo.lock").read_text(encoding="utf-8"))
    matches = [package["version"] for package in lock["package"]
               if package.get("name") == name and package.get("source") == REGISTRY_SOURCE]
    if len(matches) != 1:
        raise ValueError(f"Cargo.lock must contain exactly one registry version of {name}")
    return matches[0]


EXPECTED_KRR_VERSION = locked_registry_version("katana-render-runtime")
EXPECTED_OFFICE_PACKAGES = {name: locked_registry_version(name) for name in (
    "office2pdf", "office2pdf-docx-rs", "office2pdf-umya-spreadsheet"
)}
VERSION_RE = re.compile(r"^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$")
ROOT_V8_LINE = re.compile(r"^v8 v(?P<version>[^\s]+)", re.MULTILINE)


def run(command: list[str], *, cwd: Path, environment: dict[str, str]) -> str:
    merged_environment = os.environ.copy()
    merged_environment.update(environment)
    completed = subprocess.run(
        command,
        cwd=cwd,
        env=merged_environment,
        check=False,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
    )
    if completed.returncode != 0:
        raise RuntimeError(f"{' '.join(command)} failed:\n{completed.stdout}")
    return completed.stdout


def prepare_consumer(destination: Path, version: str) -> Path:
    consumer = destination / "consumer"
    shutil.copytree(TEMPLATE, consumer)
    shutil.copyfile(ROOT / "assets/fixtures/multi-format/representative.docx", consumer / "fixtures/representative.docx")
    manifest_path = consumer / "Cargo.toml"
    manifest = manifest_path.read_text(encoding="utf-8")
    placeholder = 'katana-document-viewer = "__KDV_VERSION__"'
    replacement = f'katana-document-viewer = "={version}"'
    if manifest.count(placeholder) != 1:
        raise RuntimeError("registry consumer template must contain one KDV version placeholder")
    manifest_path.write_text(manifest.replace(placeholder, replacement), encoding="utf-8")
    return consumer


def manifest_errors(manifest_path: Path, version: str) -> list[str]:
    manifest = toml_loads(manifest_path.read_text(encoding="utf-8"))
    dependencies = manifest.get("dependencies", {})
    declared = dependencies.get("katana-document-viewer")
    if declared != f"={version}":
        return ["registry consumer must use the exact published KDV version."]
    if "path" in manifest_path.read_text(encoding="utf-8") or "git" in manifest_path.read_text(
        encoding="utf-8"
    ):
        return ["registry consumer must not use path or git dependencies."]
    return []


def package_errors(metadata: dict[str, object], version: str) -> list[str]:
    packages = metadata.get("packages")
    if not isinstance(packages, list):
        return ["cargo metadata did not return packages."]
    resolve = metadata.get("resolve")
    if not isinstance(resolve, dict) or not isinstance(resolve.get("root"), str):
        return ["cargo metadata did not identify the registry consumer root."]
    root_id = resolve["root"]
    records = [package for package in packages if isinstance(package, dict)]
    if len(records) != len(packages):
        return ["cargo metadata returned an invalid package record."]
    errors = non_registry_source_errors(records, root_id)
    matches = [
        package
        for package in records
        if package.get("name") == "katana-document-viewer" and package.get("version") == version
    ]
    if len(matches) != 1:
        errors.append("fresh consumer did not resolve exactly one published KDV package.")
    elif matches[0].get("source") != REGISTRY_SOURCE:
        errors.append("fresh consumer KDV package must resolve from crates.io, not path or git.")
    if any(package.get("name") == "v8" for package in records):
        errors.append("fresh consumer must not add a separate V8 crate.")
    errors.extend(
        exact_registry_package_errors(records, "katana-render-runtime", EXPECTED_KRR_VERSION)
    )
    for name, expected in EXPECTED_OFFICE_PACKAGES.items():
        errors.extend(exact_registry_package_errors(records, name, expected))
        if sum(package.get("name") == name for package in records) != 1:
            errors.append(f"fresh consumer must not retain another {name} version.")
    zip_versions = [package.get("version") for package in records if package.get("name") == "zip"]
    if not zip_versions or any(
        not isinstance(version, str) or not version.startswith("9.") for version in zip_versions
    ):
        errors.append("fresh consumer must use ZIP 9 without legacy ZIP versions.")
    return errors


def non_registry_source_errors(records: list[dict[str, object]], root_id: str) -> list[str]:
    errors: list[str] = []
    for package in records:
        if package.get("id") == root_id:
            continue
        if package.get("source") == REGISTRY_SOURCE:
            continue
        name = package.get("name")
        source = package.get("source")
        errors.append(
            "fresh consumer resolved a non-registry dependency: "
            f"{name!r} from {source!r}."
        )
    return errors


def exact_registry_package_errors(
    records: list[dict[str, object]], name: str, version: str
) -> list[str]:
    matches = [
        package
        for package in records
        if package.get("name") == name and package.get("version") == version
    ]
    if len(matches) != 1:
        return [f"fresh consumer must resolve exactly {name} {version}."]
    if matches[0].get("source") != REGISTRY_SOURCE:
        return [f"fresh consumer {name} {version} must resolve from crates.io."]
    return []


def private_v8_errors(metadata: dict[str, object]) -> list[str]:
    packages = metadata.get("packages")
    if not isinstance(packages, list):
        return ["fresh consumer metadata has no package list."]
    matches = [p for p in packages if isinstance(p, dict) and p.get("name") == "katana-render-runtime" and p.get("version") == EXPECTED_KRR_VERSION and p.get("source") == REGISTRY_SOURCE]
    if len(matches) != 1 or not isinstance(matches[0].get("manifest_path"), str):
        return ["fresh consumer KRR registry manifest is missing or ambiguous."]
    root = Path(matches[0]["manifest_path"]).parent
    try:
        provenance = json.loads((root / "vendor/private-v8/PROVENANCE.json").read_text(encoding="utf-8"))
        build = (root / "build.rs").read_text(encoding="utf-8")
    except (OSError, ValueError) as error:
        return [f"fresh consumer KRR private V8 metadata is unavailable: {error}"]
    if not isinstance(provenance, dict) or provenance.get("version") != EXPECTED_V8_VERSION:
        return [f"fresh consumer KRR must provide private V8 {EXPECTED_V8_VERSION}."]
    if "vendor/private-v8/build.rs" not in build:
        return ["fresh consumer KRR private V8 build integration is missing."]
    return []


def tree_errors(tree: str, inverse: str) -> list[str]:
    errors: list[str] = []
    duplicates = ROOT_V8_LINE.findall(tree)
    if duplicates:
        errors.append("fresh consumer has duplicate V8 versions: " + ", ".join(duplicates))
    if inverse.strip():
        errors.append("fresh consumer must not resolve a separate V8 crate.")
    return errors


def office_conversion_marker_errors(output: str, mode: str) -> list[str]:
    marker = "stage=office.conversion "
    observed = output.count(marker)
    expected = 1 if mode == "cold" else 0
    if observed == expected:
        return []
    return [
        f"fresh consumer Office conversion marker mismatch for {mode}: "
        f"expected {expected}, observed {observed}."
    ]


def validate(version: str) -> list[str]:
    if VERSION_RE.fullmatch(version) is None:
        return [f"invalid published KDV version: {version}"]
    with tempfile.TemporaryDirectory(prefix="kdv-v8-registry-consumer-") as directory:
        temporary = Path(directory)
        consumer = prepare_consumer(temporary, version)
        manifest_path = consumer / "Cargo.toml"
        errors = manifest_errors(manifest_path, version)
        if errors:
            return errors
        environment = {"CARGO_TARGET_DIR": str(temporary / "target")}
        run(["cargo", "generate-lockfile", "--manifest-path", str(manifest_path)], cwd=consumer, environment=environment)
        metadata = json.loads(
            run(
                [
                    "cargo",
                    "metadata",
                    "--manifest-path",
                    str(manifest_path),
                    "--locked",
                    "--format-version=1",
                ],
                cwd=consumer,
                environment=environment,
            )
        )
        errors.extend(package_errors(metadata, version))
        errors.extend(private_v8_errors(metadata))
        if errors:
            return errors
        run(
            ["cargo", "build", "--manifest-path", str(manifest_path), "--locked"],
            cwd=consumer,
            environment=environment,
        )
        for mode in ("cold", "restart"):
            output = run(
                ["cargo", "run", "--manifest-path", str(manifest_path), "--locked", "--", mode],
                cwd=consumer,
                environment={**environment, "DEBUG": "true"},
            )
            errors.extend(office_conversion_marker_errors(output, mode))
        if errors:
            return errors
        duplicates = run(
            [
                "cargo",
                "tree",
                "--manifest-path",
                str(manifest_path),
                "--locked",
                "--edges",
                "normal",
                "-d",
            ],
            cwd=consumer,
            environment=environment,
        )
        return tree_errors(duplicates, "")



def self_test() -> None:
    with tempfile.TemporaryDirectory(prefix="kdv-consumer-lock-test-") as directory:
        lock_path = Path(directory) / "Cargo.lock"
        lock_path.write_text(
            '[[package]]\nname = "example"\nversion = "1.2.3"\n'
            f'source = "{REGISTRY_SOURCE}"\n', encoding="utf-8"
        )
        assert locked_registry_version("example", lock_path) == "1.2.3"
        lock_path.write_text(lock_path.read_text(encoding="utf-8").replace("1.2.3", "1.2.4"), encoding="utf-8")
        assert locked_registry_version("example", lock_path) == "1.2.4"
        try:
            locked_registry_version("missing", lock_path)
        except ValueError:
            pass
        else:
            raise AssertionError("missing registry package must fail closed")
    with tempfile.TemporaryDirectory(prefix="kdv-v8-registry-consumer-self-test-") as directory:
        manifest_path = prepare_consumer(Path(directory), "0.5.6") / "Cargo.toml"
        assert not manifest_errors(manifest_path, "0.5.6")
    metadata = registry_metadata()
    assert package_errors(metadata, "0.5.6") == []
    with tempfile.TemporaryDirectory(prefix="kdv-krr-provenance-self-test-") as directory:
        root = Path(directory)
        vendor = root / "vendor/private-v8"
        vendor.mkdir(parents=True)
        manifest = root / "Cargo.toml"
        manifest.write_text("", encoding="utf-8")
        metadata["packages"][2]["manifest_path"] = str(manifest)
        assert private_v8_errors(metadata)
        (vendor / "PROVENANCE.json").write_text(json.dumps({"version": EXPECTED_V8_VERSION}), encoding="utf-8")
        (root / "build.rs").write_text('include!("vendor/private-v8/build.rs");', encoding="utf-8")
        assert private_v8_errors(metadata) == []
        (vendor / "PROVENANCE.json").write_text('{"version":"0.0.0"}', encoding="utf-8")
        assert private_v8_errors(metadata)
        (vendor / "PROVENANCE.json").write_text(json.dumps({"version": EXPECTED_V8_VERSION}), encoding="utf-8")
        (root / "build.rs").write_text("", encoding="utf-8")
        assert private_v8_errors(metadata)
    legacy_zip = registry_metadata()
    legacy_zip["packages"].append(
        {"name": "zip", "version": "2.5.0", "source": REGISTRY_SOURCE}
    )
    assert "fresh consumer must use ZIP 9 without legacy ZIP versions." in package_errors(
        legacy_zip, "0.5.6"
    )
    legacy_fork = registry_metadata()
    legacy_fork["packages"].append(
        {"name": "office2pdf-docx-rs", "version": "0.1.0", "source": REGISTRY_SOURCE}
    )
    assert "fresh consumer must not retain another office2pdf-docx-rs version." in package_errors(
        legacy_fork, "0.5.6"
    )
    missing_office = registry_metadata()
    missing_office["packages"] = [
        package for package in missing_office["packages"] if package["name"] != "office2pdf"
    ]
    assert f"fresh consumer must resolve exactly office2pdf {EXPECTED_OFFICE_PACKAGES['office2pdf']}." in package_errors(
        missing_office, "0.5.6"
    )
    published_krr = registry_metadata()
    published_krr["packages"][2]["version"] = EXPECTED_KRR_VERSION
    assert package_errors(published_krr, "0.5.6") == []
    previous_krr = registry_metadata()
    previous_krr["packages"][2]["version"] = "0.0.0"
    assert f"fresh consumer must resolve exactly katana-render-runtime {EXPECTED_KRR_VERSION}." in package_errors(
        previous_krr, "0.5.6"
    )
    metadata["packages"].append({"name": "v8", "version": "152.2.0", "source": "git+https://example.invalid/v8"})
    assert package_errors(metadata, "0.5.6") == [
        "fresh consumer resolved a non-registry dependency: 'v8' from "
        "'git+https://example.invalid/v8'.",
        "fresh consumer must not add a separate V8 crate.",
    ]
    missing_viewer = registry_metadata()
    missing_viewer["packages"] = [
        package
        for package in missing_viewer["packages"]
        if package["name"] != "katana-document-viewer"
    ]
    assert "fresh consumer did not resolve exactly one published KDV package." in package_errors(
        missing_viewer, "0.5.6"
    )
    path_krr = registry_metadata()
    path_krr["packages"][2]["source"] = None
    assert "fresh consumer resolved a non-registry dependency: 'katana-render-runtime' from None." in package_errors(
        path_krr, "0.5.6"
    )
    assert tree_errors("katana-document-viewer v0.5.6\n", "") == []
    assert tree_errors("v8 v150.0.0\n", "v8 v150.0.0\n")
    marker = "stage=office.conversion "
    assert office_conversion_marker_errors(marker, "cold") == []
    assert office_conversion_marker_errors("", "restart") == []
    assert office_conversion_marker_errors("", "cold")
    assert office_conversion_marker_errors(marker, "restart")



def registry_metadata() -> dict[str, object]:
    root_id = "kdv-v8-registry-consumer 0.1.0 (path+file:///consumer)"
    return {
        "packages": [
            {
                "id": root_id,
                "name": "kdv-v8-registry-consumer",
                "version": "0.1.0",
                "source": None,
            },
            {
                "id": "katana-document-viewer 0.5.6 (registry)",
                "name": "katana-document-viewer",
                "version": "0.5.6",
                "source": REGISTRY_SOURCE,
            },
            {
                "id": f"katana-render-runtime {EXPECTED_KRR_VERSION} (registry)",
                "name": "katana-render-runtime",
                "version": EXPECTED_KRR_VERSION,
                "source": REGISTRY_SOURCE,
            },
            *[
                {"name": name, "version": version, "source": REGISTRY_SOURCE}
                for name, version in EXPECTED_OFFICE_PACKAGES.items()
            ],
            {"name": "zip", "version": "9.1.2", "source": REGISTRY_SOURCE},
        ],
        "resolve": {"root": root_id},
    }


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("version", nargs="?")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        print("registry consumer link self-test passed")
        return 0
    if args.version is None:
        parser.error("version is required unless --self-test is used")
    try:
        errors = validate(args.version)
    except RuntimeError as error:
        print(f"registry consumer link failed: {error}")
        return 1
    if errors:
        for error in errors:
            print(f"registry consumer link failed: {error}")
        return 1
    print(f"registry consumer link passed: katana-document-viewer {args.version}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
