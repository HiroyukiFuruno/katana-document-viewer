import importlib.util
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch


from scripts.maintenance.length_guard_fixture import LengthGuardFixture

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("file_length_guard", ROOT / "scripts/maintenance/file_length_guard.py")
assert SPEC and SPEC.loader
guard = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(guard)
git_helper = sys.modules["file_length_guard_git"]


class FileLengthGuardBatchTests(LengthGuardFixture):
    def init_repo(self, root: Path) -> None:
        subprocess.run(["git", "init", "-q"], cwd=root, check=True)
        (root / ".gitignore").write_text("", encoding="utf-8")
        subprocess.run(["git", "add", ".gitignore"], cwd=root, check=True)
        subprocess.run(["git", "commit", "-qm", "base"], cwd=root, check=True)

    def test_large_staged_set_uses_one_index_and_one_blob_batch(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.init_repo(root)
            for index in range(256):
                path = root / "src" / f"item-{index}.py"
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text("x\n", encoding="utf-8")
            subprocess.run(["git", "add", "src"], cwd=root, check=True)
            calls = []
            original = git_helper.subprocess.run

            def counted(command, *args, **kwargs):
                if command[:3] == ["git", "ls-files", "--stage"] or command[:3] == ["git", "cat-file", "--batch"]:
                    calls.append(command[:3])
                return original(command, *args, **kwargs)

            with patch.object(git_helper.subprocess, "run", side_effect=counted):
                status, result = guard.run(root, "changed")
            self.assertEqual(status, 0)
            self.assertEqual(result["checked"], 512)
            self.assertEqual(calls.count(["git", "ls-files", "--stage"]), 1)
            self.assertEqual(calls.count(["git", "cat-file", "--batch"]), 1)

    def test_unmerged_index_fails_closed_even_when_diff_filters_it_out(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.init_repo(root)
            path = root / "src" / "conflict.py"
            path.parent.mkdir()
            path.write_text("base\n", encoding="utf-8")
            subprocess.run(["git", "add", "src"], cwd=root, check=True)
            subprocess.run(["git", "commit", "-qm", "base-file"], cwd=root, check=True)
            subprocess.run(["git", "branch", "side"], cwd=root, check=True)
            path.write_text("main\n", encoding="utf-8")
            subprocess.run(["git", "commit", "-qam", "main-change"], cwd=root, check=True)
            subprocess.run(["git", "switch", "-q", "side"], cwd=root, check=True)
            path.write_text("side\n", encoding="utf-8")
            subprocess.run(["git", "commit", "-qam", "side-change"], cwd=root, check=True)
            subprocess.run(["git", "switch", "-q", "-"], cwd=root, check=True)
            merge = subprocess.run(["git", "merge", "side", "-m", "merge"], cwd=root, capture_output=True, text=True)
            self.assertNotEqual(merge.returncode, 0)
            with self.assertRaises(ValueError):
                guard.run(root, "changed")


if __name__ == "__main__":
    unittest.main()
