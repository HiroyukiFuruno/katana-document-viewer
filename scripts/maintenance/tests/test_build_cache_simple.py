import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import unittest
from unittest.mock import patch

SCRIPT = Path(__file__).resolve().parents[1] / "guard-build-cache.py"
spec = importlib.util.spec_from_file_location("build_cache", SCRIPT)
cache = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cache)


class BuildCacheTest(unittest.TestCase):
    def test_just_test_honors_requested_cargo_jobs(self):
        root = Path(__file__).resolve().parents[3]
        result = subprocess.run(
            ["just", "--dry-run", "test"],
            cwd=root,
            env=dict(os.environ, JOBS="1"),
            capture_output=True,
            text=True,
            check=True,
        )
        commands = [line for line in (result.stdout + result.stderr).splitlines() if " test -j " in line]
        self.assertEqual(len(commands), 3)
        for command in commands:
            self.assertIn(" test -j 1 ", command)

    def setUp(self):
        environment = os.environ.copy()
        # A hook can export its parent repository location. Fixture Git commands
        # must never inherit it, even when called with a different working directory.
        git_options = subprocess.check_output(
            ["git", "rev-parse", "--local-env-vars"], text=True
        ).splitlines()
        for name in (*git_options, "CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "CARGO_BUILD_BUILD_DIR"):
            environment.pop(name, None)
        isolation = patch.dict(os.environ, environment, clear=True)
        isolation.start()
        self.addCleanup(isolation.stop)

    def test_fixture_ignores_git_hook_repository_settings(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inherited_git = root / "parent.git"
            environment = dict(
                os.environ,
                PYTHONPATH=str(Path(__file__).parent),
                GIT_DIR=str(inherited_git),
                GIT_WORK_TREE=str(root / "parent-tree"),
                GIT_INDEX_FILE=str(root / "parent-index"),
            )
            result = subprocess.run(
                [sys.executable, "-m", "unittest",
                 "test_build_cache_simple.BuildCacheTest.test_git_install_with_source_template_fails_before_running_cargo"],
                env=environment,
                capture_output=True,
                text=True,
                timeout=30,
            )
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertFalse(inherited_git.exists())
            self.assertFalse((root / "parent-index").exists())

    def test_fixture_ignores_inherited_cargo_output_settings(self):
        with tempfile.TemporaryDirectory() as directory:
            inherited = str(Path(directory) / "parent-output")
            environment = dict(os.environ, PYTHONPATH=str(Path(__file__).parent))
            for name in ("CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "CARGO_BUILD_BUILD_DIR"):
                environment[name] = inherited
            result = subprocess.run(
                [sys.executable, "-m", "unittest", "test_build_cache_simple.BuildCacheTest.test_git_install_uses_cargo_home_config_without_local_config"],
                env=environment,
                capture_output=True,
                text=True,
                timeout=30,
            )
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_install_relative_build_target_env_is_measured_from_invocation(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source, outside = root / "crate", root / "outside"
            (source / "src").mkdir(parents=True)
            outside.mkdir()
            (source / "Cargo.toml").write_text('[package]\nname="guard_env_fixture"\nversion="0.1.0"\nedition="2021"\n[workspace]\n', encoding="utf-8")
            (source / "src/main.rs").write_text("fn main() {}\n", encoding="utf-8")
            target = outside / "relative-target"
            target.mkdir()
            marker = target / "active"
            marker.write_bytes(b"occupied")
            guard = root / "guard.py"
            guard.write_text(SCRIPT.read_text(encoding="utf-8").replace("MAX_BYTES = 40 * 1024**3", "MAX_BYTES = 1"), encoding="utf-8")
            env = dict(os.environ, CARGO_HOME=str(root / "cargo-home"), CARGO_BUILD_TARGET_DIR="relative-target")
            env.pop("CARGO_TARGET_DIR", None)
            env.pop("CARGO_BUILD_BUILD_DIR", None)
            result = subprocess.run([sys.executable, str(guard), "--", "cargo", "install", "--offline", "--path", str(source), "--root", str(root / "installed")], cwd=outside, env=env, capture_output=True, text=True, timeout=30)
            self.assertNotEqual(result.returncode, 0, result.stderr)
            self.assertIn("exceeds 40 GiB", result.stderr)
            self.assertEqual(marker.read_bytes(), b"occupied")
            self.assertFalse((root / "installed").exists())

    def test_over_limit_preserves_concurrent_sidebar_output_directory(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "src").mkdir()
            (root / "src" / "lib.rs").write_text("pub fn fixture() {}\n", encoding="utf-8")
            (root / "Cargo.toml").write_text('[package]\nname="guard_sidebar_fixture"\nversion="0.1.0"\nedition="2021"\n[workspace]\n', encoding="utf-8")
            target = root / "target"
            target.mkdir()
            (target / "existing").write_bytes(b"occupied")
            ready = root / "ready"
            release = root / "release"
            output = target / "kdv-storybook-window-sidebar-large-smoke.png"
            writer = subprocess.Popen([
                sys.executable, "-c",
                "import pathlib,sys,time; pathlib.Path(sys.argv[1]).touch(); release=pathlib.Path(sys.argv[2]); "
                "exec('while not release.exists():\\n time.sleep(0.01)'); "
                "pathlib.Path(sys.argv[3]).write_bytes(b'png')",
                str(ready), str(release), str(output),
            ])
            previous = Path.cwd()
            try:
                deadline = time.monotonic() + 5
                while not ready.exists() and time.monotonic() < deadline:
                    time.sleep(0.01)
                self.assertTrue(ready.exists(), "writer did not start")
                os.chdir(root)
                env = os.environ.copy()
                env["CARGO_HOME"] = str(root / "cargo-home")
                env.pop("CARGO_TARGET_DIR", None)
                env.pop("CARGO_BUILD_BUILD_DIR", None)
                env.pop("CARGO_BUILD_TARGET_DIR", None)
                with patch.dict(os.environ, env, clear=True), patch.object(cache, "MAX_BYTES", 1):
                    self.assertEqual(cache.run(["cargo", "check", "--offline"]), 1)
                release.touch()
                self.assertEqual(writer.wait(timeout=10), 0)
                self.assertEqual(output.read_bytes(), b"png")
            finally:
                os.chdir(previous)
                if writer.poll() is None:
                    writer.terminate()
                    writer.wait(timeout=5)

    def test_git_install_with_source_template_fails_before_running_cargo(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "crate"
            (source / "src").mkdir(parents=True)
            (source / "Cargo.toml").write_text('[package]\nname = "guard_git_template"\nversion = "0.1.0"\nedition = "2021"\n', encoding="utf-8")
            (source / "src" / "main.rs").write_text("fn main() {}\n", encoding="utf-8")
            subprocess.run(["git", "init", "-q", str(source)], check=True)
            subprocess.run(["git", "-C", str(source), "add", "Cargo.toml", "src/main.rs"], check=True)
            subprocess.run(["git", "-C", str(source), "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-qm", "fixture"], check=True)
            env = dict(os.environ, CARGO_HOME=str(root / "cargo-home"), CARGO_BUILD_BUILD_DIR="{cargo-cache-home}/build/{workspace-path-hash}")
            env.pop("CARGO_TARGET_DIR", None)
            raw = subprocess.run(["cargo", "install", "--git", source.as_uri(), "--root", str(root / "raw-install")], cwd=root, env=env, capture_output=True, text=True)
            self.assertEqual(raw.returncode, 0, raw.stderr)
            guarded = subprocess.run([sys.executable, str(SCRIPT), "--", "cargo", "install", "--git", source.as_uri(), "--root", str(root / "guarded-install")], cwd=root, env=env, capture_output=True, text=True)
            self.assertNotEqual(guarded.returncode, 0)
            self.assertIn("source workspace", guarded.stderr)
            self.assertFalse((root / "guarded-install").exists())

    def test_git_install_rejects_unresolvable_source_dependent_build_dir(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            home = root / "cargo-home"
            home.mkdir()
            external = root / "extra.toml"
            external.write_text('[build]\nbuild-dir = "{workspace-root}/intermediate"\n', encoding="utf-8")
            included = home / "included.toml"
            included.write_text('[build]\nbuild-dir = "{workspace-path-hash}/intermediate"\n', encoding="utf-8")
            env = dict(os.environ, CARGO_HOME=str(home))
            env.pop("CARGO_TARGET_DIR", None)
            env.pop("CARGO_BUILD_BUILD_DIR", None)
            command = ["cargo", "install", "--git", "https://example.invalid/repo"]
            cases = [
                (dict(env, CARGO_BUILD_BUILD_DIR="{cargo-cache-home}/build/{workspace-path-hash}"), command),
                (env, ["cargo", "--config", 'build.build-dir="{workspace-root}/intermediate"', *command[1:]]),
                (env, ["cargo", "--config", str(external), *command[1:]]),
            ]
            for selected_env, selected_command in cases:
                with self.subTest(command=selected_command, value=selected_env.get("CARGO_BUILD_BUILD_DIR")):
                    with patch.dict(os.environ, selected_env, clear=True):
                        with self.assertRaisesRegex(ValueError, "source workspace"):
                            cache.output_directories(selected_command)
            (home / "config.toml").write_text('include = ["included.toml"]\n', encoding="utf-8")
            with patch.dict(os.environ, env, clear=True):
                with self.assertRaisesRegex(ValueError, "source workspace"):
                    cache.output_directories(command)

    def test_git_install_build_dir_check_respects_config_precedence(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            home = root / "cargo-home"
            home.mkdir()
            (home / "config.toml").write_text('[build]\nbuild-dir = "{workspace-root}/ignored"\n', encoding="utf-8")
            fixed = str(root / "fixed")
            env = {"CARGO_HOME": str(home), "CARGO_BUILD_BUILD_DIR": fixed}
            cache.reject_source_dependent_git_build_dir(env, [], root)
            env["CARGO_BUILD_BUILD_DIR"] = "{workspace-path-hash}/ignored"
            cache.reject_source_dependent_git_build_dir(env, ["build.build-dir=" + json.dumps(fixed)], root)
            template = 'build.build-dir="{workspace-root}/build"'
            fixed_override = "build.build-dir=" + json.dumps(fixed)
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
            root = Path(directory)
            source = root / "crate"
            (source / "src").mkdir(parents=True)
            (source / "Cargo.toml").write_text('[package]\nname = "guard_install_fixture"\nversion = "0.1.0"\nedition = "2021"\n', encoding="utf-8")
            (source / "src" / "main.rs").write_text('fn main() {}\n', encoding="utf-8")
            outside = root / "outside"
            outside.mkdir()
            env = dict(os.environ)
            env.pop("CARGO_TARGET_DIR", None)
            env.pop("CARGO_BUILD_BUILD_DIR", None)
            result = subprocess.run([sys.executable, str(SCRIPT), "--", "cargo", "install", "--path", "../crate", "--root", str(root / "installed"), "--offline"], cwd=outside, env=env, capture_output=True, text=True, encoding="utf-8")
            self.assertEqual(result.returncode, 0, result.stderr)
            executable = "guard_install_fixture.exe" if os.name == "nt" else "guard_install_fixture"
            self.assertTrue((root / "installed" / "bin" / executable).is_file())

    def test_install_path_uses_source_config_but_cli_target_uses_invocation_directory(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "crate"
            outside = root / "outside"
            (source / "src").mkdir(parents=True)
            (source / ".cargo").mkdir()
            (outside / ".cargo").mkdir(parents=True)
            (source / "Cargo.toml").write_text("[package]\nname = \"guard_config_fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n", encoding="utf-8")
            (source / "src" / "main.rs").write_text("fn main() {}\n", encoding="utf-8")
            (source / ".cargo" / "config.toml").write_text("[build]\ntarget-dir = \"source-target\"\n", encoding="utf-8")
            (outside / ".cargo" / "config.toml").write_text("[build]\ntarget-dir = \"outside-target\"\n", encoding="utf-8")
            previous = Path.cwd()
            try:
                os.chdir(outside)
                env = dict(os.environ)
                env.pop("CARGO_TARGET_DIR", None)
                env.pop("CARGO_BUILD_BUILD_DIR", None)
                with patch.dict(os.environ, env, clear=True):
                    configured = cache.output_directories(["cargo", "install", "--offline", "--path", "../crate"])
                    explicit = cache.output_directories(["cargo", "install", "--offline", "--path", "../crate", "--target-dir", "relative-target"])
                    (outside / "extra.toml").write_text("[build]\ntarget-dir = \"file-target\"\n", encoding="utf-8")
                    file_config = cache.output_directories(["cargo", "--config", "extra.toml", "install", "--offline", "--path", "../crate"])
                    (outside / "extra=equals.toml").write_text("[build]\ntarget-dir = \"equals-target\"\n", encoding="utf-8")
                    equals_config = cache.output_directories(["cargo", "--config", "extra=equals.toml", "install", "--offline", "--path", "../crate"])
                    inline_config = cache.output_directories(["cargo", "--config", "build.target-dir = \"inline-target\"", "install", "--offline", "--path", "../crate"])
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
            root = Path(directory)
            previous = Path.cwd()
            try:
                os.chdir(root)
                with patch.dict(os.environ, {"CARGO_TARGET_DIR": str(root / "output")}, clear=False):
                    directories = cache.output_directories(["cargo", "install", "--offline", "--locked", "example-package"])
                self.assertIn((root / "output").resolve(), directories)
            finally:
                os.chdir(previous)

    def test_install_build_dir_templates_keep_cargo_expansion(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "crate"
            outside = root / "outside"
            (source / "src").mkdir(parents=True)
            outside.mkdir()
            (source / "Cargo.toml").write_text("[package]\nname = \"guard_template_fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n", encoding="utf-8")
            (source / "src" / "main.rs").write_text("fn main() {}\n", encoding="utf-8")
            home = root / "cargo-home"
            home.mkdir()
            env = dict(os.environ, CARGO_HOME=str(home))
            env.pop("CARGO_TARGET_DIR", None)
            env.pop("CARGO_BUILD_BUILD_DIR", None)
            previous = Path.cwd()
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
            root = Path(directory)
            source = root / "crate"
            outside = root / "outside"
            (source / "src").mkdir(parents=True)
            (source / "intermediate").mkdir()
            outside.mkdir()
            (source / "Cargo.toml").write_text("[package]\nname = \"guard_limit_fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n", encoding="utf-8")
            (source / "src" / "main.rs").write_text("fn main() {}\n", encoding="utf-8")
            marker = source / "intermediate" / "active"
            marker.write_bytes(b"occupied")
            guard = root / "guard.py"
            guard.write_text(SCRIPT.read_text(encoding="utf-8").replace("MAX_BYTES = 40 * 1024**3", "MAX_BYTES = 1"), encoding="utf-8")
            env = dict(os.environ)
            env.pop("CARGO_TARGET_DIR", None)
            env.pop("CARGO_BUILD_BUILD_DIR", None)
            config = "build.build-dir=" + json.dumps("{workspace-root}/intermediate")
            result = subprocess.run([sys.executable, str(guard), "--", "cargo", "--config", config, "install", "--offline", "--path", str(source), "--target-dir", str(root / "target"), "--root", str(root / "installed")], cwd=outside, env=env, capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("exceeds 40 GiB", result.stderr)
            self.assertEqual(marker.read_bytes(), b"occupied")
            self.assertFalse((root / "installed").exists())

    def test_git_install_resolves_relative_cargo_home_from_original_directory(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            home = root / "relative-home"
            home.mkdir()
            (home / "config.toml").write_text("[build]\ntarget-dir = \"home-target\"\n", encoding="utf-8")
            previous = Path.cwd()
            env = dict(os.environ, CARGO_HOME="relative-home")
            env.pop("CARGO_TARGET_DIR", None)
            env.pop("CARGO_BUILD_BUILD_DIR", None)
            try:
                os.chdir(root)
                with patch.dict(os.environ, env, clear=True):
                    directories = cache.output_directories(["cargo", "install", "--git", "https://example.invalid/repo"])
                self.assertIn((root / "home-target").resolve(), directories)
            finally:
                os.chdir(previous)

    def test_install_from_git_outside_workspace_uses_temporary_output(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "crate"
            (source / "src").mkdir(parents=True)
            (source / "Cargo.toml").write_text('[package]\nname = "guard_git_install"\nversion = "0.1.0"\nedition = "2021"\n', encoding="utf-8")
            (source / "src" / "main.rs").write_text('fn main() {}\n', encoding="utf-8")
            subprocess.run(["git", "init", "-q", str(source)], check=True)
            subprocess.run(["git", "-C", str(source), "add", "Cargo.toml", "src/main.rs"], check=True)
            subprocess.run(["git", "-C", str(source), "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-qm", "fixture"], check=True)
            outside = root / "outside"
            (outside / ".cargo").mkdir(parents=True)
            (outside / ".cargo" / "config.toml").write_text("[build]\ntarget-dir = \"unrelated-target\"\n", encoding="utf-8")
            (outside / "unrelated-target").mkdir()
            (outside / "unrelated-target" / "active").write_bytes(b"occupied")
            guard = root / "guard.py"
            guard.write_text(SCRIPT.read_text(encoding="utf-8").replace("MAX_BYTES = 40 * 1024**3", "MAX_BYTES = 1"), encoding="utf-8")
            env = dict(os.environ, CARGO_HOME=str(root / "cargo-home"))
            env.pop("CARGO_TARGET_DIR", None)
            env.pop("CARGO_BUILD_BUILD_DIR", None)
            result = subprocess.run([sys.executable, str(guard), "--", "cargo", "install", "--git", source.as_uri(), "--root", str(root / "installed")], cwd=outside, env=env, capture_output=True, text=True, encoding="utf-8")
            self.assertEqual(result.returncode, 0, result.stderr)
            executable = "guard_git_install.exe" if os.name == "nt" else "guard_git_install"
            self.assertTrue((root / "installed" / "bin" / executable).is_file())
            (root / "cargo-home" / "config.toml").write_text("[build]\ntarget-dir = \"global-target\"\n", encoding="utf-8")
            result = subprocess.run([sys.executable, str(guard), "--", "cargo", "install", "--git", source.as_uri(), "--root", str(root / "installed-global")], cwd=outside, env=env, capture_output=True, text=True, encoding="utf-8")
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertTrue((root / "global-target").is_dir())
            self.assertTrue((outside / "unrelated-target" / "active").is_file())

    def test_git_install_uses_cargo_home_config_without_local_config(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            outside = root / "outside"
            home = root / "cargo-home"
            (outside / ".cargo").mkdir(parents=True)
            home.mkdir()
            (outside / ".cargo" / "config.toml").write_text("[build]\ntarget-dir = \"outside-target\"\n", encoding="utf-8")
            (home / "config.toml").write_text("[build]\ntarget-dir = \"global-target\"\n", encoding="utf-8")
            previous = Path.cwd()
            env = dict(os.environ, CARGO_HOME=str(home))
            env.pop("CARGO_TARGET_DIR", None)
            env.pop("CARGO_BUILD_BUILD_DIR", None)
            try:
                os.chdir(outside)
                with patch.dict(os.environ, env, clear=True):
                    directories = cache.output_directories(["cargo", "install", "--git", "https://example.invalid/repo"])
                self.assertIn((root / "global-target").resolve(), directories)
                self.assertNotIn((outside / "outside-target").resolve(), directories)
            finally:
                os.chdir(previous)

    def test_install_from_path_resolves_cli_target_and_separate_build_directory(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "crate"
            (source / "src").mkdir(parents=True)
            (source / "Cargo.toml").write_text('[package]\nname = "guard_install_paths"\nversion = "0.1.0"\nedition = "2021"\n', encoding="utf-8")
            (source / "src" / "main.rs").write_text('fn main() {}\n', encoding="utf-8")
            previous = Path.cwd()
            try:
                os.chdir(root)
                with patch.dict(os.environ, {"CARGO_TARGET_DIR": str(root / "environment"), "CARGO_BUILD_BUILD_DIR": str(root / "intermediate")}):
                    directories = cache.output_directories(["cargo", "install", "--offline", "--path=crate", "--target-dir", str(root / "explicit")])
                self.assertEqual(set(directories), {(root / "explicit").resolve(), (root / "intermediate").resolve()})
            finally:
                os.chdir(previous)

    def test_install_relative_path_resolves_from_cargo_changed_directory(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            outside = root / "outside"
            outside.mkdir()
            metadata = subprocess.CompletedProcess([], 0, stdout=json.dumps({"target_directory": str(root / "target")}))
            with patch.dict(os.environ, {"CARGO_TARGET_DIR": "relative-target", "CARGO_BUILD_BUILD_DIR": "relative-build"}):
                with patch.object(cache.subprocess, "run", return_value=metadata) as run:
                    cache.output_directories(["cargo", "+nightly", "-Z", "unstable-options", "-C", str(outside), "--config", "extra.toml", "install", "--path", "../crate"])
            command = run.call_args.args[0]
            self.assertEqual(run.call_args.kwargs["env"]["CARGO_TARGET_DIR"], str((outside / "relative-target").resolve()))
            self.assertEqual(run.call_args.kwargs["env"]["CARGO_BUILD_BUILD_DIR"], str((outside / "relative-build").resolve()))
            self.assertEqual(command[command.index("--config") + 1], str((outside / "extra.toml").resolve()))
            self.assertEqual(command[:5], ["cargo", "+nightly", "-Z", "unstable-options", "metadata"])
            self.assertEqual(run.call_args.kwargs["cwd"], (root / "crate").resolve())
            self.assertEqual(command[command.index("--manifest-path") + 1], str((root / "crate" / "Cargo.toml").resolve()))

    def test_concurrent_real_cargo_preserves_other_target(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            fixture_script = root / "scripts" / "maintenance" / SCRIPT.name
            fixture_script.parent.mkdir(parents=True)
            fixture_script.write_text(SCRIPT.read_text(encoding="utf-8").replace("MAX_BYTES = 40 * 1024**3", "MAX_BYTES = 1024**2"), encoding="utf-8")
            (root / "src").mkdir()
            (root / "Cargo.toml").write_text('[package]\nname = "guard_fixture"\nversion = "0.1.0"\nedition = "2021"\n')
            (root / "src" / "lib.rs").write_text('pub fn fixture() -> u8 { 1 }\n')
            target = root / "target"
            target.mkdir()
            marker = target / "active-artifact"
            marker.write_bytes(b"x" * (2 * 1024**2))
            env = dict(os.environ, CARGO_TARGET_DIR=str(root / "alternate"))
            command = [sys.executable, str(fixture_script), "--", "cargo", "check", "--offline"]
            processes = [subprocess.Popen(command, cwd=root, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE) for _ in range(2)]
            for process in processes:
                stdout, stderr = process.communicate(timeout=90)
                self.assertEqual(process.returncode, 0, (stdout, stderr))
            self.assertTrue(marker.exists())
            self.assertTrue((root / "alternate" / "debug").is_dir())

    def test_over_limit_real_cargo_preserves_its_target(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "src").mkdir()
            (root / "Cargo.toml").write_text('[package]\nname = "guard_limit_fixture"\nversion = "0.1.0"\nedition = "2021"\n', encoding="utf-8")
            (root / "src" / "lib.rs").write_text('pub fn fixture() {}\n', encoding="utf-8")
            target = root / "output"
            target.mkdir()
            marker = target / "active-artifact"
            marker.write_bytes(b"active build")
            fixture_script = root / "guard.py"
            fixture_script.write_text(SCRIPT.read_text(encoding="utf-8").replace("MAX_BYTES = 40 * 1024**3", "MAX_BYTES = 1"), encoding="utf-8")
            result = subprocess.run([sys.executable, str(fixture_script), "--", "cargo", "--offline", "check", "--target-dir", str(target)], cwd=root, capture_output=True, text=True, encoding="utf-8")
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("exceeds 40 GiB", result.stderr)
            self.assertEqual(marker.read_bytes(), b"active build")

    def test_real_cargo_resolves_cli_and_separate_build_directory(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "src").mkdir()
            (root / "Cargo.toml").write_text('[package]\nname = "guard_paths_fixture"\nversion = "0.1.0"\nedition = "2021"\n', encoding="utf-8")
            (root / "src" / "lib.rs").write_text('pub fn fixture() {}\n', encoding="utf-8")
            previous = Path.cwd()
            try:
                os.chdir(root)
                with patch.dict(os.environ, {"CARGO_TARGET_DIR": str(root / "environment"), "CARGO_BUILD_BUILD_DIR": str(root / "intermediate")}):
                    directories = cache.output_directories(["cargo", "check", "--offline", "--target-dir", str(root / "explicit")])
                self.assertEqual(set(directories), {(root / "explicit").resolve(), (root / "intermediate").resolve()})
            finally:
                os.chdir(previous)

    def test_real_cargo_does_not_double_count_hardlinked_artifacts(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "src").mkdir()
            (root / "Cargo.toml").write_text('[package]\nname = "guard_links_fixture"\nversion = "0.1.0"\nedition = "2021"\n', encoding="utf-8")
            (root / "src" / "lib.rs").write_text('pub fn fixture() {}\n', encoding="utf-8")
            target = root / "output"
            target.mkdir()
            artifact = target / "artifact"
            artifact.write_bytes(b"x" * (700 * 1024))
            os.link(artifact, target / "linked-artifact")
            fixture_script = root / "guard.py"
            fixture_script.write_text(SCRIPT.read_text(encoding="utf-8").replace("MAX_BYTES = 40 * 1024**3", "MAX_BYTES = 1024**2"), encoding="utf-8")
            result = subprocess.run([sys.executable, str(fixture_script), "--", "cargo", "check", "--offline", "--target-dir", str(target)], cwd=root, capture_output=True, text=True, encoding="utf-8")
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertTrue(artifact.exists())

    def test_hardlinks_across_output_directories_are_counted_once(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            first, second = root / "target", root / "build"
            first.mkdir()
            second.mkdir()
            artifact = first / "artifact"
            artifact.write_bytes(b"shared")
            os.link(artifact, second / "link")
            seen = set()
            self.assertEqual(cache.target_size(first, seen) + cache.target_size(second, seen), len(b"shared"))

    def test_build_preserves_existing_and_unrelated_targets(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for name in ("target", "other-target"):
                (root / name).mkdir()
                (root / name / "artifact").write_bytes(b"existing build")
            command = ["cargo", "build", "--target-dir", str(root / "other-target")]
            with patch.object(cache, "output_directories", return_value=[root / "other-target"]), patch.object(cache.subprocess, "call", return_value=0) as call:
                self.assertEqual(cache.run(command), 0)
            for name in ("target", "other-target"):
                self.assertEqual((root / name / "artifact").read_bytes(), b"existing build")
            call.assert_called_once_with(command)

    def test_command_failure_is_propagated(self):
        with patch.object(cache, "output_directories", return_value=[]), patch.object(cache.subprocess, "call", return_value=7):
            self.assertEqual(cache.run(["cargo", "test"]), 7)


if __name__ == "__main__":
    unittest.main()
