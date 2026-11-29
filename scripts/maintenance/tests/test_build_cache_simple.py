import importlib.util
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

SCRIPT = Path(__file__).resolve().parents[1] / "guard-build-cache.py"
spec = importlib.util.spec_from_file_location("build_cache", SCRIPT)
cache = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cache)


class BuildCacheTest(unittest.TestCase):
    def test_removed_file_during_scan_is_ignored(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            with patch.object(cache.os, "walk", return_value=[(str(root), [], ["gone"])]):
                self.assertEqual(cache.target_size(root), 0)

    def test_threshold_removes_target_before_command(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            target = root / "target"
            target.mkdir()
            (target / "artifact").write_bytes(b"1234")
            with patch.object(cache, "MAX_BYTES", 3), patch.object(cache.subprocess, "call", return_value=0) as call:
                self.assertEqual(cache.run(root, ["cargo", "build"]), 0)
            self.assertFalse(target.exists())
            call.assert_called_once_with(["cargo", "build"])

    def test_below_threshold_keeps_target_and_propagates_failure(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            target = root / "target"
            target.mkdir()
            (target / "artifact").write_bytes(b"123")
            with patch.object(cache, "MAX_BYTES", 3), patch.object(cache.subprocess, "call", return_value=7):
                self.assertEqual(cache.run(root, ["cargo", "build"]), 7)
            self.assertTrue(target.exists())

    def test_format_does_not_remove_build_output(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            target = root / "target"
            target.mkdir()
            (target / "artifact").write_bytes(b"1234")
            with patch.object(cache, "MAX_BYTES", 3), patch.object(cache.subprocess, "call", return_value=0):
                self.assertEqual(cache.run(root, ["cargo", "fmt"]), 0)
            self.assertTrue(target.exists())


if __name__ == "__main__":
    unittest.main()
