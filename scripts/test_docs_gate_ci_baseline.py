import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

from scripts.release.git_fixture_environment import isolated_git_fixture


ROOT = Path(__file__).resolve().parents[1]


class BaselineDocsGateTests(unittest.TestCase):
    def test_ci_uses_both_scripts_from_baseline(self):
        for name in ("test-and-build.yml", "release-preflight.yml"):
            workflow = (ROOT / ".github/workflows" / name).read_text(encoding="utf-8")
            self.assertIn('$BASE_SHA:scripts/docs_gate.py', workflow)
            self.assertIn('$BASE_SHA:scripts/docs_gate_markdown.py', workflow)

        with isolated_git_fixture(), tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            repo, runner = root / "repo", root / "runner"
            repo.mkdir()
            runner.mkdir()
            (repo / "scripts").mkdir()
            for name in ("docs_gate.py", "docs_gate_markdown.py"):
                shutil.copy(ROOT / "scripts" / name, repo / "scripts" / name)
            subprocess.run(["git", "init", "-q"], cwd=repo, check=True)
            subprocess.run(["git", "add", "scripts"], cwd=repo, check=True)
            subprocess.run(
                ["git", "-c", "user.name=test", "-c", "user.email=test@example.invalid",
                 "commit", "-qm", "baseline"], cwd=repo, check=True,
            )
            for name in ("docs_gate.py", "docs_gate_markdown.py"):
                source = subprocess.check_output(["git", "show", f"HEAD:scripts/{name}"], cwd=repo)
                (runner / name).write_bytes(source)
            (repo / "scripts/docs_gate_markdown.py").write_text("raise RuntimeError('untrusted')\n")
            env = os.environ.copy()
            env["GITHUB_OUTPUT"] = str(root / "output")
            result = subprocess.run(
                [sys.executable, str(runner / "docs_gate.py"), "ci", "HEAD", "HEAD",
                 "refs/heads/release/example"], cwd=repo, env=env, capture_output=True, text=True,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertIn("Full validation required", result.stdout)


if __name__ == "__main__":
    unittest.main()
