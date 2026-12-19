import importlib.util
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


from scripts.maintenance.length_guard_fixture import LengthGuardFixture

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("file_length_guard", ROOT / "scripts/maintenance/file_length_guard.py")
assert SPEC and SPEC.loader
guard = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(guard)


class FileLengthGuardTests(LengthGuardFixture):
    def write(self, root: Path, name: str, text: str) -> Path:
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8", newline="")
        subprocess.run(["git", "add", name], cwd=root, check=True, capture_output=True)
        return path

    def test_full_scope_reports_existing_violation_and_changed_scope_enumerates_untracked(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            self.write(root, ".gitignore", "")
            subprocess.run(["git", "commit", "-qm", "base"], cwd=root, check=True)
            good = self.write(root, "src/good.py", "x\n" * 200)
            bad = self.write(root, "src/bad.rs", "x\n" * 201)
            subprocess.run(["git", "reset", "-q"], cwd=root, check=True)
            status, changed = guard.run(root, "changed")
            self.assertEqual(status, 1)
            self.assertEqual({item["path"] for item in changed["files"]}, {str(good.resolve()), str(bad.resolve())})
            self.assertEqual(changed["violations"], 1)
            status, full = guard.run(root, "full")
            self.assertEqual(status, 1)
            self.assertEqual(full["violations"], 1)
            self.assertEqual(next(item for item in full["files"] if item.get("language") == "rust")["status"], "violation")
            self.assertEqual(bad.read_text(encoding="utf-8").count("\n"), 201)

    def test_language_path_and_newline_boundaries(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            py = self.write(root, "scripts/tool", "#!/usr/bin/env python3\r\n" + "x\r\n" * 199)
            doc = self.write(root, "docs/guide.md", "x\n" * 500)
            status, result = guard.run(root, "full")
            self.assertEqual(status, 0)
            records = {item["path"]: item for item in result["files"]}
            self.assertEqual(records[str(py.resolve())]["lines"], 200)
            self.assertEqual(records[str(doc.resolve())]["status"], "ignored")

    def test_nul_is_an_error_and_staged_worktree_mismatch_is_seen(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            path = self.write(root, "src/tool.py", "x\n" * 200)
            subprocess.run(["git", "commit", "-qm", "base"], cwd=root, check=True)
            path.write_text("x\n" * 201, encoding="utf-8")
            subprocess.run(["git", "add", str(path)], cwd=root, check=True)
            path.write_text("x\n", encoding="utf-8")
            status, result = guard.run(root, "changed")
            self.assertEqual(status, 1)
            self.assertEqual([(item["source"], item["status"]) for item in result["files"]],
                             [("worktree", "ok"), ("index", "violation")])
            subprocess.run(["git", "add", str(path)], cwd=root, check=True)
            path.write_text("x\n" * 201, encoding="utf-8")
            status, result = guard.run(root, "changed")
            self.assertEqual(status, 1)
            self.assertEqual([(item["source"], item["status"]) for item in result["files"]],
                             [("worktree", "violation"), ("index", "ok")])
            path.write_bytes(b"x\x00")
            status, result = guard.run(root, "changed")
            self.assertEqual(status, 1)
            self.assertEqual(result["files"][0]["status"], "error")

    def test_automation_files_are_implementation_but_generic_yaml_is_not(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            justfile = self.write(root, "Justfile", "x\n" * 201)
            imported = self.write(root, "just/build.just", "x\n" * 201)
            workflow = self.write(root, ".github/workflows/check.yml", "name: check\n")
            hook = self.write(root, "lefthook.yml", "x\n" * 201)
            generic = self.write(root, "openspec/spec.yaml", "x\n" * 500)
            status, result = guard.run(root, "full")
            self.assertEqual(status, 1)
            records = {item["path"]: item for item in result["files"]}
            self.assertEqual(records[str(justfile.resolve())]["language"], "justfile")
            self.assertEqual(records[str(imported.resolve())]["language"], "justfile")
            self.assertEqual(records[str(imported.resolve())]["status"], "violation")
            self.assertEqual(records[str(workflow.resolve())]["language"], "github-actions")
            self.assertEqual(records[str(hook.resolve())]["status"], "violation")
            self.assertEqual(records[str(generic.resolve())]["status"], "ignored")

    def test_complete_staged_cancellation_still_checks_index(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            path = root / "src/tool.py"
            path.parent.mkdir()
            path.write_text("x\n", encoding="utf-8")
            subprocess.run(["git", "add", str(path)], cwd=root, check=True)
            subprocess.run(["git", "commit", "-qm", "base"], cwd=root, check=True)
            path.write_text("x\n" * 201, encoding="utf-8")
            subprocess.run(["git", "add", str(path)], cwd=root, check=True)
            path.write_text("x\n", encoding="utf-8")
            status, result = guard.run(root, "changed")
            self.assertEqual(status, 1)
            self.assertEqual([(item["source"], item["status"]) for item in result["files"]],
                             [("worktree", "ok"), ("index", "violation")])

    def test_symlink_path_fails_closed(self) -> None:
        with tempfile.TemporaryDirectory() as directory, tempfile.TemporaryDirectory() as outside:
            root = Path(directory)
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            (root / ".gitignore").write_text("", encoding="utf-8")
            subprocess.run(["git", "add", ".gitignore"], cwd=root, check=True)
            subprocess.run(["git", "commit", "-qm", "base"], cwd=root, check=True)
            target = Path(outside) / "outside.py"
            target.write_text("x\n", encoding="utf-8")
            link = root / "link.py"
            link.symlink_to(target)
            subprocess.run(["git", "add", str(link)], cwd=root, check=True)
            with self.assertRaises(ValueError):
                guard.run(root, "changed")

    def test_rename_with_newline_path_is_enumerated(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            old = self.write(root, "src/old.py", "x\n")
            subprocess.run(["git", "commit", "-qm", "base"], cwd=root, check=True)
            new = root / "src/name with\nnewline.py"
            old.rename(new)
            subprocess.run(["git", "add", "-A"], cwd=root, check=True)
            status, result = guard.run(root, "changed")
            self.assertEqual(status, 0)
            self.assertEqual(result["files"][0]["path"], str(new.resolve()))

    def test_cli_rejects_untracked_201_lines_and_nul(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            (root / ".gitignore").write_text("", encoding="utf-8")
            subprocess.run(["git", "add", ".gitignore"], cwd=root, check=True)
            subprocess.run(["git", "commit", "-qm", "base"], cwd=root, check=True)
            path = root / "untracked.py"
            path.write_text("x\n" * 201, encoding="utf-8")
            command = [sys.executable, str(ROOT / "scripts/maintenance/file_length_guard.py"),
                       str(root), "--scope", "changed"]
            result = subprocess.run(command, capture_output=True, text=True, check=False)
            self.assertEqual(result.returncode, 1)
            path.write_bytes(b"x\x00")
            result = subprocess.run(command, capture_output=True, text=True, check=False)
            self.assertEqual(result.returncode, 1)


if __name__ == "__main__":
    unittest.main()
