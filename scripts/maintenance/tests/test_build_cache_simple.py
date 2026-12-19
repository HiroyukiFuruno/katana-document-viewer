"""Build-cache guard tests for hook isolation and source validation."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

try:
    from .build_cache_test_support import BuildCacheTestBase, SCRIPT, cache
    from .build_cache_paths_tests import BuildCachePathTests
    from .build_cache_outputs_tests import BuildCacheOutputTests
    from .build_cache_outputs_extra_tests import BuildCacheOutputExtraTests
except ImportError:
    from build_cache_test_support import BuildCacheTestBase, SCRIPT, cache
    from build_cache_paths_tests import BuildCachePathTests
    from build_cache_outputs_tests import BuildCacheOutputTests
    from build_cache_outputs_extra_tests import BuildCacheOutputExtraTests


class BuildCacheTest(BuildCacheTestBase):
    def _test_commands(self, *args, **environment):
        # just の UTF-8 出力を Windows の既定コードページに依存させない。
        run = subprocess.run(
            ["just", *args, "test"], cwd=SCRIPT.parents[2],
            env=dict(os.environ, JOBS="1", **environment),
            capture_output=True, encoding="utf-8",
        )
        self.assertEqual(run.returncode, 0, run.stderr)
        return run

    def test_only_hosted_releases_reclaim_finished_workspace_test_outputs(self):
        for workflow, runner, actions, enabled in (
            ("release-preflight", "github-hosted", "true", True),
            ("Release", "github-hosted", "true", True),
            ("CI", "github-hosted", "true", False),
            ("Release", "self-hosted", "true", False),
            ("release-preflight", "github-hosted", "", False),
            ("", "", "", False),
        ):
            with self.subTest(workflow=workflow, runner=runner, actions=actions):
                # Python から別の bash を起動せず、レシピを実行するシェルで分岐と順序を確認する。
                result = self._test_commands(
                    "CARGO=echo", GITHUB_ACTIONS=actions,
                    RUNNER_ENVIRONMENT=runner, GITHUB_WORKFLOW=workflow,
                )
                commands = result.stdout.splitlines()
                self.assertEqual(len(commands), 4 if enabled else 3, commands)
                self.assertIn("--workspace", commands[0])
                if enabled:
                    self.assertEqual(commands[1], "clean --profile dev -p katana-document-viewer --locked")
                self.assertIn("-p kdv-storybook", commands[-2])
                self.assertIn("mouse_click_uses_external_scroll_for_scroll_independent_scene --", commands[-1])
                self.assertEqual(sum(line.startswith("clean ") for line in commands), int(enabled))

    def test_just_test_honors_requested_cargo_jobs(self):
        plan = self._test_commands("--dry-run")
        commands = [line for line in (plan.stdout + plan.stderr).splitlines() if " test -j " in line]
        self.assertEqual(len(commands), 3)
        for command in commands:
            self.assertIn(" test -j 1 ", command)

    def test_fixture_ignores_git_hook_repository_settings(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inherited_git = root / "parent.git"
            environment = dict(os.environ, PYTHONPATH=str(Path(__file__).parent),
                               GIT_DIR=str(inherited_git), GIT_WORK_TREE=str(root / "parent-tree"),
                               GIT_INDEX_FILE=str(root / "parent-index"))
            result = subprocess.run([sys.executable, "-m", "unittest",
                "test_build_cache_simple.BuildCacheTest.test_git_install_with_source_template_fails_before_running_cargo"],
                env=environment, capture_output=True, text=True, timeout=30)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertFalse(inherited_git.exists())
            self.assertFalse((root / "parent-index").exists())

    def test_fixture_ignores_inherited_cargo_output_settings(self):
        with tempfile.TemporaryDirectory() as directory:
            inherited = str(Path(directory) / "parent-output")
            environment = dict(os.environ, PYTHONPATH=str(Path(__file__).parent))
            for name in ("CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "CARGO_BUILD_BUILD_DIR"):
                environment[name] = inherited
            result = subprocess.run([sys.executable, "-m", "unittest",
                "build_cache_outputs_tests.BuildCacheOutputTests.test_git_install_uses_cargo_home_config_without_local_config"],
                env=environment, capture_output=True, text=True, timeout=30)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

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
            cases = [(dict(env, CARGO_BUILD_BUILD_DIR="{cargo-cache-home}/build/{workspace-path-hash}"), command),
                     (env, ["cargo", "--config", 'build.build-dir="{workspace-root}/intermediate"', *command[1:]]),
                     (env, ["cargo", "--config", str(external), *command[1:]])]
            for selected_env, selected_command in cases:
                with self.subTest(command=selected_command):
                    with patch.dict(os.environ, selected_env, clear=True):
                        with self.assertRaisesRegex(ValueError, "source workspace"):
                            cache.output_directories(selected_command)
            (home / "config.toml").write_text('include = ["included.toml"]\n', encoding="utf-8")
            with patch.dict(os.environ, env, clear=True):
                with self.assertRaisesRegex(ValueError, "source workspace"):
                    cache.output_directories(command)


if __name__ == "__main__":
    unittest.main()
