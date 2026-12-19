import os
import json
from pathlib import Path
import runpy
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch


MAINTENANCE = Path(__file__).resolve().parents[1]
cache = runpy.run_path(str(MAINTENANCE / "registry_cache.py"))
WRAPPER = MAINTENANCE / "registry-cache-wrapper.sh"


class RegistryCacheTest(unittest.TestCase):
    @unittest.skipUnless(os.name == "posix" and shutil.which("cargo") and shutil.which("sccache"),
                         "Cargo and sccache are required")
    def test_real_registry_reuse_source_change_and_failure_cleanup(self):
        cargo_home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo")).resolve()
        registry = cargo_home / "registry/src"
        candidates = sorted(registry.glob("index.crates.io-*/itoa-1.0.*/Cargo.toml"))
        if not candidates:
            self.skipTest("itoa registry source is not available offline")
        version = candidates[-1].parent.name.removeprefix("itoa-")
        # 親の一時領域が深い場合でも macOS の Unix ソケット長を超えない。
        with tempfile.TemporaryDirectory(dir="/tmp", prefix="kdv-sccache-") as directory:
            root = Path(directory).resolve()
            self.assertLess(len(os.fsencode(root / "server.sock")), 104)
            project = root / "project"
            (project / "src").mkdir(parents=True)
            (project / "Cargo.toml").write_text(
                f'[package]\nname="kdv-cache-fixture"\nversion="0.1.0"\nedition="2021"\n'
                f'[dependencies]\nitoa="={version}"\n')
            env = {key: value for key, value in os.environ.items() if not key.startswith("SCCACHE_")}
            env.update(SCCACHE_DIR=str(root / "cache"), SCCACHE_SERVER_UDS=str(root / "server.sock"),
                       SCCACHE_CACHE_SIZE="64M", SCCACHE_CONF=os.devnull, RUSTC_WRAPPER=str(WRAPPER),
                       WORKSPACE_REGISTRY_SRC=str(registry), WORKSPACE_SCCACHE=shutil.which("sccache"),
                       CARGO_INCREMENTAL="0", CARGO_BUILD_JOBS="1")
            def run(index, value, flags="", fails=False):
                (project / "src/lib.rs").write_text(
                    '#[test] fn value() { assert_eq!(itoa::Buffer::new().format(' + value + '), "' + value + '"); }')
                receipt = root / f"receipt-{index}.json"
                result = subprocess.run([sys.executable, str(MAINTENANCE / "scoped-cargo.py"),
                                         "--root", str(root / "outputs"), "--receipt", str(receipt),
                                         "--", "test", "--offline"], cwd=project,
                                        env=env | {"RUSTFLAGS": flags}, capture_output=True, text=True, timeout=120)
                self.assertEqual(result.returncode != 0, fails, result.stderr)
                self.assertEqual(json.loads(receipt.read_text())["retained_bytes"], 0)
                self.assertFalse(list((root / "outputs").glob("kdv-cargo-*")))
                report = json.loads(subprocess.check_output(["sccache", "--show-stats", "--stats-format", "json"], env=env))
                return tuple(report["stats"][key]["counts"].get("Rust", 0) for key in ("cache_hits", "cache_misses"))
            try:
                self.assertEqual(run(1, "11"), (0, 1))
                self.assertEqual(run(2, "12"), (1, 1))
                self.assertEqual(run(3, "13", "-Copt-level=1"), (1, 2))
                run(4, "missing_value", fails=True)
            finally:
                subprocess.run(["sccache", "--stop-server"], env=env, capture_output=True, timeout=15)

    @unittest.skipUnless(os.name == "posix", "shared cache uses a POSIX socket")
    def test_unconfigured_local_check_uses_shared_bounded_cache(self):
        settings = cache["settings"]
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for system, machine, limit in (("darwin", "arm64", "4G"), ("darwin", "x86_64", "8G"),
                                           ("linux", "aarch64", "8G")):
                with self.subTest(system=system, machine=machine), patch("sys.platform", system), \
                        patch("platform.machine", return_value=machine), patch("pathlib.Path.home", return_value=root), \
                        patch("shutil.which", return_value="/usr/bin/sccache"):
                    actual = settings(root / "checkout", ["test", "--locked"], {"PATH": "/bin"})
                self.assertEqual(actual["SCCACHE_CACHE_SIZE"], limit)
                self.assertEqual(actual["WORKSPACE_SCCACHE"], "/usr/bin/sccache")
                self.assertTrue(actual["SCCACHE_DIR"].endswith(f"/sccache-{system}-{machine}/objects"))
                self.assertEqual(actual["RUSTC_WRAPPER"], str(WRAPPER))

    def test_explicit_settings_and_formal_commands_are_preserved(self):
        settings = cache["settings"]
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for env in ({"CI": "true"}, {"WORKSPACE_RUST_CACHE": "0"}, {"RUSTC_WRAPPER": ""},
                        {"CARGO_TARGET_DIR": "elsewhere"}, {"SCCACHE_DIR": "elsewhere"}):
                self.assertEqual(settings(root, ["test"], env), {})
            for args in (["test", "--release"], ["test", "--target=x"], ["test", "--profile=bench"]):
                self.assertEqual(settings(root, args, {}), {})
            config = root / ".cargo"
            config.mkdir()
            (config / "config.toml").write_text('[build]\nrustc-wrapper = "custom"\n')
            self.assertEqual(settings(root, ["test"], {}), {})

    def test_absent_sccache_and_unwritable_cache_fall_back(self):
        settings = cache["settings"]
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            with patch("pathlib.Path.home", return_value=root), patch("shutil.which", return_value=None):
                self.assertEqual(settings(root / "checkout", ["test"], {"PATH": "/empty"}), {})
            with patch("pathlib.Path.home", return_value=root), patch("shutil.which", return_value="/bin/sccache"), \
                    patch("pathlib.Path.mkdir", side_effect=PermissionError("denied")):
                self.assertEqual(settings(root / "checkout", ["test"], {"PATH": "/bin"}), {})

    @unittest.skipUnless(os.name == "posix", "shell wrapper requires POSIX")
    def test_only_registry_libraries_use_cache(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            registry = root / "registry"
            calls = root / "calls"
            fake_cache = root / "sccache"
            fake_cache.write_text('#!/bin/sh\nprintf cache >> "$CALLS"\nexec "$@"\n')
            fake_cache.chmod(0o755)
            env = os.environ.copy() | {"WORKSPACE_REGISTRY_SRC": str(registry),
                                       "WORKSPACE_SCCACHE": str(fake_cache),
                                       "SCCACHE_DIR": str(root / "objects"), "CALLS": str(calls)}
            env.pop("CARGO_PRIMARY_PACKAGE", None)
            def run(manifest, *args, extra=None):
                return subprocess.run([str(WRAPPER), "/usr/bin/true", *args],
                                      env=env | {"CARGO_MANIFEST_DIR": str(manifest)} | (extra or {}),
                                      check=True)
            run(root / "workspace", "--crate-type", "lib")
            run(registry / "index" / "crate", "--crate-type", "bin")
            run(registry / "index" / "crate", "--crate-type", "lib", "-Cincremental=tmp")
            run(registry / "index" / "crate", "--crate-type", "lib", extra={"CARGO_PRIMARY_PACKAGE": "1"})
            run(registry / "index" / "katana-ui-core-0.8.2", "--crate-type", "lib", extra={"CARGO_PKG_NAME": "katana-ui-core"})
            self.assertFalse(calls.exists())
            run(registry / "index" / "crate", "--crate-type", "lib")
            self.assertEqual(calls.read_text(), "cache")
            run(registry / "index" / "crate", "--crate-type=rlib")
            self.assertEqual(calls.read_text(), "cachecache")
            subprocess.run([str(WRAPPER), "/usr/bin/true", "--crate-type", "lib"],
                           env=env | {"WORKSPACE_REGISTRY_SRC": "", "CARGO_MANIFEST_DIR": "/tmp/a/b"}, check=True)
            self.assertEqual(calls.read_text(), "cachecache")


if __name__ == "__main__":
    unittest.main()
