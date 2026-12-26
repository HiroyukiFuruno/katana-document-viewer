from __future__ import annotations
import io
import json
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path
from typing import Any, Callable
from build_candidate_registry_common import CRATES_IO_INDEX_URL, ENTRYPOINT, MAX_MANIFEST_BYTES, SCRIPT_DIR
from build_candidate_registry_input_validation import RegistryError, package_features, validate_loopback_url
from build_candidate_registry_registry_builder import build_registry, dependency_entries, file_sha256, read_manifest, resolve_crate_path
from build_candidate_registry_output import index_path


def self_test() -> None:
    def check(condition: bool, message: str) -> None:
        if not condition:
            raise RegistryError(f"self-test failed: {message}")

    def expect_registry_error(action: Callable[[], Any], message: str) -> None:
        try:
            action()
        except RegistryError:
            return
        raise RegistryError(f"self-test failed: {message}")

    def write_crate(path: Path, members: list[tuple[str, bytes]]) -> None:
        with tarfile.open(path, mode="w:gz") as archive:
            for member_name, content in members:
                info = tarfile.TarInfo(member_name)
                info.size = len(content)
                archive.addfile(info, io.BytesIO(content))

    with tempfile.TemporaryDirectory(prefix="candidate-registry-", dir=SCRIPT_DIR) as temporary:
        root = Path(temporary)
        crate = root / "tiny-package-0.1.0.crate"
        content = b'[package]\nname = "tiny-package"\nversion = "0.1.0"\n\n[dependencies]\nepaint_default_fonts = "0.1"\nserde = "1"\n'
        write_crate(crate, [("tiny-package-0.1.0/Cargo.toml", content)])
        output = root / "registry"
        evidence = build_registry(crate, output, None, None, "http://127.0.0.1:39001")
        expected_index = output / "index" / index_path("tiny-package")
        check(Path(evidence["paths"]["index"]) == Path("index") / index_path("tiny-package"), "index path")
        check(expected_index.is_file(), "index file")
        metadata = json.loads(expected_index.read_text(encoding="utf-8"))
        check(metadata["cksum"] == file_sha256(crate), "checksum")
        check({dependency["registry"] for dependency in metadata["deps"]} == {CRATES_IO_INDEX_URL}, "crates.io dependency registry")
        check({dependency["name"] for dependency in metadata["deps"]} == {"epaint_default_fonts", "serde"}, "dependency names")
        config = json.loads((output / "index" / "config.json").read_text(encoding="utf-8"))
        check(config["dl"] == "http://127.0.0.1:39001/crates/{crate}/{version}/download", "static download URL template")
        download = output / "crates" / "tiny-package" / "0.1.0" / "download"
        check(download.is_file(), "download layout")
        check(download.relative_to(output).as_posix() == config["dl"].format(crate="tiny-package", version="0.1.0").removeprefix("http://127.0.0.1:39001/"), "download URL/layout match")
        check(download.read_bytes() == crate.read_bytes(), "download contents")
        check(json.loads((output / "candidate-registry-evidence.json").read_text(encoding="utf-8"))["package"]["sha256"] == file_sha256(crate), "evidence")
        link = root / "output-link"
        link.symlink_to(root / "missing-output", target_is_directory=True)
        try:
            build_registry(crate, link, None, None, "http://127.0.0.1:39001")
        except RegistryError:
            pass
        else:
            raise RegistryError("self-test failed: symlink output was accepted")
        crate_link = root / "crate-link"
        crate_link.symlink_to(crate)
        try:
            resolve_crate_path(crate_link)
        except RegistryError:
            pass
        else:
            raise RegistryError("self-test failed: symlink crate was accepted")
        bad_gzip = root / "bad-gzip.crate"
        bad_gzip.write_bytes(b"not a gzip archive")
        expect_registry_error(
            lambda: read_manifest(bad_gzip, None, None),
            "malformed gzip escaped RegistryError",
        )
        failed_cli = subprocess.run(
            [sys.executable, str(Path(ENTRYPOINT).resolve()), str(bad_gzip), str(root / "bad-registry")],
            capture_output=True,
            check=False,
            text=True,
        )
        check(failed_cli.returncode == 2, "malformed gzip CLI exit status")
        check("UnboundLocalError" not in failed_cli.stderr, "malformed gzip leaked implementation error")
        missing_manifest = root / "missing-manifest.crate"
        write_crate(missing_manifest, [("tiny-package-0.1.0/README.md", b"missing manifest")])
        expect_registry_error(
            lambda: read_manifest(missing_manifest, None, None),
            "missing manifest escaped RegistryError",
        )
        invalid_toml = root / "invalid-toml.crate"
        write_crate(invalid_toml, [("tiny-package-0.1.0/Cargo.toml", b"[package\n")])
        expect_registry_error(
            lambda: read_manifest(invalid_toml, None, None),
            "invalid TOML escaped RegistryError",
        )
        unsafe_member = root / "unsafe-member.crate"
        write_crate(unsafe_member, [("../Cargo.toml", content)])
        expect_registry_error(
            lambda: read_manifest(unsafe_member, None, None),
            "unsafe member escaped RegistryError",
        )
        unsafe_link = root / "unsafe-link.crate"
        with tarfile.open(unsafe_link, mode="w:gz") as archive:
            manifest_info = tarfile.TarInfo("tiny-package-0.1.0/Cargo.toml")
            manifest_info.size = len(content)
            archive.addfile(manifest_info, io.BytesIO(content))
            link_info = tarfile.TarInfo("tiny-package-0.1.0/link")
            link_info.type = tarfile.SYMTYPE
            link_info.linkname = "Cargo.toml"
            archive.addfile(link_info)
        expect_registry_error(
            lambda: read_manifest(unsafe_link, None, None),
            "archive symlink escaped RegistryError",
        )
        oversized_manifest = root / "oversized-manifest.crate"
        write_crate(
            oversized_manifest,
            [("tiny-package-0.1.0/Cargo.toml", b"#" * (MAX_MANIFEST_BYTES + 1))],
        )
        expect_registry_error(
            lambda: read_manifest(oversized_manifest, None, None),
            "oversized manifest was accepted",
        )
        expect_registry_error(
            lambda: dependency_entries({"dependencies": {"serde": {"version": "not a requirement"}}}),
            "invalid dependency requirement was accepted",
        )
        expect_registry_error(
            lambda: dependency_entries({"dependencies": {"serde": {"version": "1", "optional": "yes"}}}),
            "string dependency boolean was accepted",
        )
        expect_registry_error(
            lambda: dependency_entries({"dependencies": {"serde": {"version": "1", "default-features": 0}}}),
            "numeric dependency boolean was accepted",
        )
        expect_registry_error(
            lambda: dependency_entries({"dependencies": {"invalid name": "1"}}),
            "invalid dependency name was accepted",
        )
        expect_registry_error(
            lambda: dependency_entries({"dependencies": {"alias": {"package": "Uppercase", "version": "1"}}}),
            "invalid dependency package alias was accepted",
        )
        expect_registry_error(
            lambda: package_features({"features": {"invalid": "not-a-list"}}),
            "invalid package feature members were accepted",
        )
        non_registry_crate = root / "non-registry-dependency.crate"
        write_crate(
            non_registry_crate,
            [
                (
                    "tiny-package-0.1.0/Cargo.toml",
                    b'[package]\nname = "tiny-package"\nversion = "0.1.0"\n\n[dependencies]\nlocal = { path = "../local", version = "1" }\n',
                )
            ],
        )
        failed_output = root / "failed-registry"
        expect_registry_error(
            lambda: build_registry(non_registry_crate, failed_output, None, None, "http://127.0.0.1:39001"),
            "non-registry dependency was accepted",
        )
        check(not failed_output.exists(), "failed registry left partial output")
        for invalid_url in (
            "https://127.0.0.1:39001",
            "http://localhost:39001",
            "http://[::1]:39001",
            "http://192.0.2.1:39001",
            "http://127.0.0.1:39001/path",
            "http://127.0.0.1:39001?query",
            "http://127.0.0.1:39001#fragment",
        ):
            try:
                validate_loopback_url(invalid_url, 39001)
            except RegistryError:
                continue
            raise RegistryError(f"self-test failed: accepted URL {invalid_url!r}")
        check(validate_loopback_url("http://127.0.0.1:39001", 39001) == "http://127.0.0.1:39001", "loopback URL")
    print("self-test: PASS")
