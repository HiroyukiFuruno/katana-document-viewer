"""Exercise the real fixture suite with an inherited, disposable Git caller."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from scripts.release.git_fixture_environment import isolated_git_fixture


ROOT = Path(__file__).resolve().parents[2]


class GitCallerIsolationTests(unittest.TestCase):
    def test_length_tests_leave_hook_caller_intact(self):
        with isolated_git_fixture(), tempfile.TemporaryDirectory() as directory:
            caller = Path(directory).resolve()
            env = dict(os.environ, GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1",
                       GIT_AUTHOR_NAME="Fixture", GIT_COMMITTER_NAME="Fixture",
                       GIT_AUTHOR_EMAIL="fixture@example.invalid", GIT_COMMITTER_EMAIL="fixture@example.invalid")
            subprocess.run(["git", "init", "-q", str(caller)], env=env, check=True)
            metadata = caller / ".git"
            env["GIT_DIR"] = str(metadata)

            def snapshot():
                return {p.relative_to(caller): p.read_bytes() for p in caller.rglob("*") if p.is_file()}

            before = snapshot()
            result = subprocess.run(
                [sys.executable, "-m", "unittest", "test_file_length_guard", "test_file_length_guard_batch"],
                cwd=ROOT, env=dict(env, PYTHONPATH=str(Path(__file__).parent)),
                capture_output=True, text=True,
            )
            self.assertTrue(before == snapshot(), "Git tests changed the caller repository")
            self.assertEqual(result.returncode, 0, result.stderr[-1200:])

    def test_mismatched_hook_and_validation_repositories_are_rejected(self):
        from scripts.docs_gate import hook_full

        with isolated_git_fixture(), tempfile.TemporaryDirectory() as directory:
            subprocess.run(["git", "init", "-q", directory], check=True)
            os.environ["GIT_DIR"] = str(Path(directory).resolve() / ".git")
            with self.assertRaisesRegex(ValueError, "checkouts differ"):
                hook_full([sys.executable, "-c", "raise AssertionError"])

    def test_check_child_does_not_inherit_hook_repository(self):
        from scripts.docs_gate import hook_full

        # 親の状態は維持し、検査から起動したプロセスだけ Git の暗黙の参照先を解除する。
        with isolated_git_fixture(), tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            subprocess.run(["git", "init", "-q", str(root)], check=True)
            os.environ.update(GIT_DIR=str(root / ".git"), GIT_WORK_TREE=str(root),
                              GIT_INDEX_FILE=str(root / ".git/index"), GIT_PREFIX="fixture/")
            code = ("import os, subprocess, sys; "
                    "names = subprocess.check_output(['git', 'rev-parse', '--local-env-vars'], text=True); "
                    "sys.exit(bool(set(names.splitlines()) & os.environ.keys()))")
            old = Path.cwd()
            try:
                os.chdir(root)
                self.assertEqual(hook_full([sys.executable, "-c", code]), 0)
                self.assertEqual(os.environ["GIT_DIR"], str(root / ".git"))
            finally:
                os.chdir(old)
