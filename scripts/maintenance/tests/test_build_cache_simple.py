import importlib.util
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

SCRIPT = Path(__file__).resolve().parents[1] / "guard-build-cache.py"
spec = importlib.util.spec_from_file_location("build_cache", SCRIPT)
cache = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cache)


class BuildCacheTest(unittest.TestCase):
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
