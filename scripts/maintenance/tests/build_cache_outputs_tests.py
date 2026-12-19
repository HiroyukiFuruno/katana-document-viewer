"""Build-cache guard tests for output protection and Git install isolation."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import unittest
from unittest.mock import patch

try:
    from .build_cache_test_support import BuildCacheTestBase, cache, SCRIPT
except ImportError:
    from build_cache_test_support import BuildCacheTestBase, cache, SCRIPT


class BuildCacheOutputTests(BuildCacheTestBase):
    def test_install_relative_build_target_env_is_measured_from_invocation(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); source = root / "crate"; outside = root / "outside"
            (source / "src").mkdir(parents=True); outside.mkdir()
            (source / "Cargo.toml").write_text('[package]\nname="guard_env_fixture"\nversion="0.1.0"\nedition="2021"\n[workspace]\n', encoding="utf-8")
            (source / "src/main.rs").write_text("fn main() {}\n", encoding="utf-8")
            target = outside / "relative-target"; target.mkdir(); marker = target / "active"; marker.write_bytes(b"occupied")
            guard = root / "guard.py"; guard.write_text(SCRIPT.read_text(encoding="utf-8").replace("MAX_BYTES = 40 * 1024**3", "MAX_BYTES = 1"), encoding="utf-8")
            env = dict(os.environ, CARGO_HOME=str(root / "cargo-home"), CARGO_BUILD_TARGET_DIR="relative-target")
            env.pop("CARGO_TARGET_DIR", None); env.pop("CARGO_BUILD_BUILD_DIR", None)
            result = subprocess.run([sys.executable, str(guard), "--", "cargo", "install", "--offline", "--path", str(source), "--root", str(root / "installed")], cwd=outside, env=env, capture_output=True, text=True, timeout=30)
            self.assertNotEqual(result.returncode, 0); self.assertIn("exceeds 40 GiB", result.stderr)
            self.assertEqual(marker.read_bytes(), b"occupied"); self.assertFalse((root / "installed").exists())

    def test_over_limit_preserves_concurrent_sidebar_output_directory(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); (root / "src").mkdir()
            (root / "src/lib.rs").write_text("pub fn fixture() {}\n", encoding="utf-8")
            (root / "Cargo.toml").write_text('[package]\nname="guard_sidebar_fixture"\nversion="0.1.0"\nedition="2021"\n[workspace]\n', encoding="utf-8")
            target = root / "target"; target.mkdir(); (target / "existing").write_bytes(b"occupied")
            ready = root / "ready"; release = root / "release"; output = target / "kdv-storybook-window-sidebar-large-smoke.png"
            writer = subprocess.Popen([sys.executable, "-c", "import pathlib,sys,time; pathlib.Path(sys.argv[1]).touch(); release=pathlib.Path(sys.argv[2]); exec('while not release.exists():\\n time.sleep(0.01)'); pathlib.Path(sys.argv[3]).write_bytes(b'png')", str(ready), str(release), str(output)])
            previous = Path.cwd()
            try:
                deadline = time.monotonic() + 5
                while not ready.exists() and time.monotonic() < deadline:
                    time.sleep(0.01)
                self.assertTrue(ready.exists(), "writer did not start"); os.chdir(root)
                env = os.environ.copy(); env["CARGO_HOME"] = str(root / "cargo-home")
                for name in ("CARGO_TARGET_DIR", "CARGO_BUILD_BUILD_DIR", "CARGO_BUILD_TARGET_DIR"):
                    env.pop(name, None)
                with patch.dict(os.environ, env, clear=True), patch.object(cache, "MAX_BYTES", 1):
                    self.assertEqual(cache.run(["cargo", "check", "--offline"]), 1)
                release.touch(); self.assertEqual(writer.wait(timeout=10), 0); self.assertEqual(output.read_bytes(), b"png")
            finally:
                os.chdir(previous)
                if writer.poll() is None:
                    writer.terminate(); writer.wait(timeout=5)

    def test_install_from_git_outside_workspace_uses_temporary_output(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); source = root / "crate"; (source / "src").mkdir(parents=True)
            (source / "Cargo.toml").write_text('[package]\nname = "guard_git_install"\nversion = "0.1.0"\nedition = "2021"\n', encoding="utf-8")
            (source / "src/main.rs").write_text('fn main() {}\n', encoding="utf-8")
            subprocess.run(["git", "init", "-q", str(source)], check=True); subprocess.run(["git", "-C", str(source), "add", "Cargo.toml", "src/main.rs"], check=True)
            subprocess.run(["git", "-C", str(source), "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-qm", "fixture"], check=True)
            outside = root / "outside"; (outside / ".cargo").mkdir(parents=True)
            (outside / ".cargo/config.toml").write_text('[build]\ntarget-dir = "unrelated-target"\n', encoding="utf-8")
            (outside / "unrelated-target").mkdir(); (outside / "unrelated-target/active").write_bytes(b"occupied")
            guard = root / "guard.py"; guard.write_text(SCRIPT.read_text(encoding="utf-8").replace("MAX_BYTES = 40 * 1024**3", "MAX_BYTES = 1"), encoding="utf-8")
            env = dict(os.environ, CARGO_HOME=str(root / "cargo-home"))
            env.pop("CARGO_TARGET_DIR", None); env.pop("CARGO_BUILD_BUILD_DIR", None)
            result = subprocess.run([sys.executable, str(guard), "--", "cargo", "install", "--git", source.as_uri(), "--root", str(root / "installed")], cwd=outside, env=env, capture_output=True, text=True, encoding="utf-8")
            self.assertEqual(result.returncode, 0, result.stderr)
            executable = "guard_git_install.exe" if os.name == "nt" else "guard_git_install"
            self.assertTrue((root / "installed/bin" / executable).is_file())
            (root / "cargo-home/config.toml").write_text('[build]\ntarget-dir = "global-target"\n', encoding="utf-8")
            result = subprocess.run([sys.executable, str(guard), "--", "cargo", "install", "--git", source.as_uri(), "--root", str(root / "installed-global")], cwd=outside, env=env, capture_output=True, text=True, encoding="utf-8")
            self.assertEqual(result.returncode, 0, result.stderr); self.assertTrue((root / "global-target").is_dir()); self.assertTrue((outside / "unrelated-target/active").is_file())

    def test_git_install_uses_cargo_home_config_without_local_config(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); outside = root / "outside"; home = root / "cargo-home"
            (outside / ".cargo").mkdir(parents=True); home.mkdir()
            (outside / ".cargo/config.toml").write_text('[build]\ntarget-dir = "outside-target"\n', encoding="utf-8")
            (home / "config.toml").write_text('[build]\ntarget-dir = "global-target"\n', encoding="utf-8")
            previous = Path.cwd(); env = dict(os.environ, CARGO_HOME=str(home)); env.pop("CARGO_TARGET_DIR", None); env.pop("CARGO_BUILD_BUILD_DIR", None)
            try:
                os.chdir(outside)
                with patch.dict(os.environ, env, clear=True):
                    directories = cache.output_directories(["cargo", "install", "--git", "https://example.invalid/repo"])
                self.assertIn((root / "global-target").resolve(), directories); self.assertNotIn((outside / "outside-target").resolve(), directories)
            finally:
                os.chdir(previous)
