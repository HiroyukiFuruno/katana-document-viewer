"""Build-cache guard tests for Cargo path and configuration resolution."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

try:
    from .build_cache_test_support import BuildCacheTestBase, cache, SCRIPT
except ImportError:
    from build_cache_test_support import BuildCacheTestBase, cache, SCRIPT


class BuildCachePathTests(BuildCacheTestBase):
    def test_git_install_build_dir_check_respects_config_precedence(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); home = root / "cargo-home"; home.mkdir(); fixed = str(root / "fixed")
            (home / "config.toml").write_text('[build]\nbuild-dir = "{workspace-root}/ignored"\n', encoding="utf-8")
            env = {"CARGO_HOME": str(home), "CARGO_BUILD_BUILD_DIR": fixed}
            cache.reject_source_dependent_git_build_dir(env, [], root)
            env["CARGO_BUILD_BUILD_DIR"] = "{workspace-path-hash}/ignored"
            cache.reject_source_dependent_git_build_dir(env, ["build.build-dir=" + json.dumps(fixed)], root)
            template = 'build.build-dir="{workspace-root}/build"'; fixed_override = "build.build-dir=" + json.dumps(fixed)
            cache.reject_source_dependent_git_build_dir(env, [template, fixed_override], root)
            with self.assertRaisesRegex(ValueError, "source workspace"):
                cache.reject_source_dependent_git_build_dir(env, [fixed_override, template], root)
            with self.assertRaisesRegex(ValueError, "source workspace"):
                cache.reject_source_dependent_git_build_dir(env, [], root)
            (home / "config").write_text('[build]\nbuild-dir = ' + json.dumps(fixed) + '\n', encoding="utf-8")
            cache.reject_source_dependent_git_build_dir({"CARGO_HOME": str(home)}, [], root)
            (home / "included.toml").write_text('[build]\nbuild-dir = "{workspace-root}/ignored"\n', encoding="utf-8")
            (home / "config").write_text('include = ["included.toml"]\n[build]\nbuild-dir = ' + json.dumps(fixed) + '\n', encoding="utf-8")
            cache.reject_source_dependent_git_build_dir({"CARGO_HOME": str(home)}, [], root)

    def test_install_from_path_outside_workspace_uses_source_manifest(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); source = root / "crate"; (source / "src").mkdir(parents=True)
            (source / "Cargo.toml").write_text('[package]\nname = "guard_install_fixture"\nversion = "0.1.0"\nedition = "2021"\n', encoding="utf-8")
            (source / "src/main.rs").write_text('fn main() {}\n', encoding="utf-8")
            outside = root / "outside"; outside.mkdir()
            env = dict(os.environ); env.pop("CARGO_TARGET_DIR", None); env.pop("CARGO_BUILD_BUILD_DIR", None)
            result = subprocess.run([sys.executable, str(SCRIPT), "--", "cargo", "install", "--path", "../crate", "--root", str(root / "installed"), "--offline"], cwd=outside, env=env, capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            executable = "guard_install_fixture.exe" if os.name == "nt" else "guard_install_fixture"
            self.assertTrue((root / "installed/bin" / executable).is_file())

    def test_install_path_uses_source_config_but_cli_target_uses_invocation_directory(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); source = root / "crate"; outside = root / "outside"
            (source / "src").mkdir(parents=True); (source / ".cargo").mkdir(); (outside / ".cargo").mkdir(parents=True)
            (source / "Cargo.toml").write_text('[package]\nname = "guard_config_fixture"\nversion = "0.1.0"\nedition = "2021"\n', encoding="utf-8")
            (source / "src/main.rs").write_text("fn main() {}\n", encoding="utf-8")
            (source / ".cargo/config.toml").write_text("[build]\ntarget-dir = \"source-target\"\n", encoding="utf-8")
            (outside / ".cargo/config.toml").write_text("[build]\ntarget-dir = \"outside-target\"\n", encoding="utf-8")
            previous = Path.cwd()
            try:
                os.chdir(outside)
                env = dict(os.environ); env.pop("CARGO_TARGET_DIR", None); env.pop("CARGO_BUILD_BUILD_DIR", None)
                with patch.dict(os.environ, env, clear=True):
                    configured = cache.output_directories(["cargo", "install", "--offline", "--path", "../crate"])
                    explicit = cache.output_directories(["cargo", "install", "--offline", "--path", "../crate", "--target-dir", "relative-target"])
                    (outside / "extra.toml").write_text("[build]\ntarget-dir = \"file-target\"\n", encoding="utf-8")
                    file_config = cache.output_directories(["cargo", "--config", "extra.toml", "install", "--offline", "--path", "../crate"])
                    (outside / "extra=equals.toml").write_text("[build]\ntarget-dir = \"equals-target\"\n", encoding="utf-8")
                    equals_config = cache.output_directories(["cargo", "--config", "extra=equals.toml", "install", "--offline", "--path", "../crate"])
                    inline_config = cache.output_directories(["cargo", "--config", 'build.target-dir = "inline-target"', "install", "--offline", "--path", "../crate"])
                    actual = subprocess.run(["cargo", "install", "--offline", "--path", "../crate", "--root", str(root / "installed")], capture_output=True, text=True)
                self.assertEqual(actual.returncode, 0, actual.stderr)
                self.assertTrue((source / "source-target").is_dir())
                self.assertIn((source / "source-target").resolve(), configured)
                self.assertIn((outside / "relative-target").resolve(), explicit)
                self.assertIn((root / "file-target").resolve(), file_config)
                self.assertIn((root / "equals-target").resolve(), equals_config)
                self.assertIn((outside / "inline-target").resolve(), inline_config)
            finally:
                os.chdir(previous)

    def test_install_without_path_resolves_explicit_target_outside_workspace(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); previous = Path.cwd()
            try:
                os.chdir(root)
                with patch.dict(os.environ, {"CARGO_TARGET_DIR": str(root / "output")}, clear=False):
                    directories = cache.output_directories(["cargo", "install", "--offline", "--locked", "example-package"])
                self.assertIn((root / "output").resolve(), directories)
            finally:
                os.chdir(previous)

    def test_install_build_dir_templates_keep_cargo_expansion(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); source = root / "crate"; outside = root / "outside"
            (source / "src").mkdir(parents=True); outside.mkdir()
            (source / "Cargo.toml").write_text('[package]\nname = "guard_template_fixture"\nversion = "0.1.0"\nedition = "2021"\n', encoding="utf-8")
            (source / "src/main.rs").write_text('fn main() {}\n', encoding="utf-8")
            home = root / "cargo-home"; home.mkdir(); env = dict(os.environ, CARGO_HOME=str(home))
            env.pop("CARGO_TARGET_DIR", None); env.pop("CARGO_BUILD_BUILD_DIR", None); previous = Path.cwd()
            try:
                os.chdir(outside)
                with patch.dict(os.environ, env, clear=True):
                    for value in ("{workspace-root}/intermediate", "{cargo-cache-home}/intermediate", "{workspace-path-hash}/intermediate", "prefix/{workspace-path-hash}/../intermediate"):
                        config = "build.build-dir=" + json.dumps(value)
                        actual = subprocess.run(["cargo", "metadata", "--offline", "--no-deps", "--format-version=1", "--manifest-path", str(source / "Cargo.toml"), "--config", config], check=True, capture_output=True, text=True)
                        expected = Path(json.loads(actual.stdout)["build_directory"]).resolve()
                        directories = cache.output_directories(["cargo", "--config", config, "install", "--offline", "--path", "../crate"])
                        self.assertIn(expected, directories)
                    with patch.dict(os.environ, {"CARGO_BUILD_BUILD_DIR": "{workspace-root}/environment-build"}):
                        directories = cache.output_directories(["cargo", "install", "--offline", "--path", "../crate"])
                    self.assertIn((source / "environment-build").resolve(), directories)
            finally:
                os.chdir(previous)

    def test_install_template_enforces_limit_without_deleting_output(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); source = root / "crate"; outside = root / "outside"
            (source / "src").mkdir(parents=True); (source / "intermediate").mkdir(); outside.mkdir()
            (source / "Cargo.toml").write_text('[package]\nname = "guard_limit_fixture"\nversion = "0.1.0"\nedition = "2021"\n', encoding="utf-8")
            (source / "src/main.rs").write_text('fn main() {}\n', encoding="utf-8")
            marker = source / "intermediate/active"; marker.write_bytes(b"occupied")
            guard = root / "guard.py"; guard.write_text(SCRIPT.read_text(encoding="utf-8").replace("MAX_BYTES = 40 * 1024**3", "MAX_BYTES = 1"), encoding="utf-8")
            env = dict(os.environ); env.pop("CARGO_TARGET_DIR", None); env.pop("CARGO_BUILD_BUILD_DIR", None)
            config = "build.build-dir=" + json.dumps("{workspace-root}/intermediate")
            result = subprocess.run([sys.executable, str(guard), "--", "cargo", "--config", config, "install", "--offline", "--path", str(source), "--target-dir", str(root / "target"), "--root", str(root / "installed")], cwd=outside, env=env, capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0); self.assertIn("exceeds 40 GiB", result.stderr)
            self.assertEqual(marker.read_bytes(), b"occupied"); self.assertFalse((root / "installed").exists())

    def test_git_install_resolves_relative_cargo_home_from_original_directory(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); home = root / "relative-home"; home.mkdir()
            (home / "config.toml").write_text('[build]\ntarget-dir = "home-target"\n', encoding="utf-8")
            previous = Path.cwd(); env = dict(os.environ, CARGO_HOME="relative-home")
            env.pop("CARGO_TARGET_DIR", None); env.pop("CARGO_BUILD_BUILD_DIR", None)
            try:
                os.chdir(root)
                with patch.dict(os.environ, env, clear=True):
                    directories = cache.output_directories(["cargo", "install", "--git", "https://example.invalid/repo"])
                self.assertIn((root / "home-target").resolve(), directories)
            finally:
                os.chdir(previous)
