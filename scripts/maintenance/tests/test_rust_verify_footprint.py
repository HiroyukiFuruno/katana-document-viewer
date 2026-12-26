import importlib.util
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch


ROOT = Path(__file__).resolve().parents[3]
SPEC = importlib.util.spec_from_file_location("verification_footprint", ROOT / "scripts/maintenance/verification_footprint.py")
assert SPEC and SPEC.loader
footprint = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(footprint)


@unittest.skipUnless(hasattr(os.stat_result, "st_blocks"), "POSIX allocated block accounting")
class VerificationFootprintTests(unittest.TestCase):
    def test_updated_object_is_remeasured_and_previous_digest_is_not_reused(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "probe.rcgu.o"
            path.write_bytes(b"x" * 65536)
            row = footprint._file_record(path)
            cache = {}
            self.assertEqual(footprint.stable_hash(row, cache), 0)
            path.write_bytes(b"y" * 65536)
            os.utime(path, ns=(row["mtime_ns"], row["mtime_ns"] + 1_000_000_000))
            with self.assertRaisesRegex(footprint.ChangedFile, "before hashing"):
                footprint._file_record(path, True, row)
            self.assertGreater(footprint.stable_hash(row, cache), 0)
            self.assertEqual(row["hash"], hashlib.sha256(path.read_bytes()).hexdigest())
            self.assertEqual(len(cache), 2)
            self.assertEqual(footprint.stable_hash(row, cache), 0)
            self.assertEqual(len(cache), 2)
            path.rename(path.with_suffix(".old"))
            path.write_bytes(b"x" * 65536)
            with self.assertRaisesRegex(RuntimeError, "identity"):
                footprint.stable_hash(row, cache)

    def test_continuous_change_never_returns_a_digest(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "busy"
            path.write_bytes(b"x")
            row = footprint._file_record(path)
            read = footprint._file_record

            def update(path, include_hash=False, expected=None):
                if include_hash:
                    stamp = expected["mtime_ns"] + 1_000_000_000
                    os.utime(path, ns=(stamp, stamp))
                return read(path, include_hash, expected)

            with patch.object(footprint, "_file_record", update):
                with self.assertRaises(footprint.ChangedFile):
                    footprint.stable_hash(row, {})
            self.assertIsNone(row["hash"])

    def test_cross_root_duplicates_and_hardlinks_are_accounted_once(self):
        with tempfile.TemporaryDirectory() as directory:
            base = Path(directory)
            left, right = base / "left", base / "right"
            left.mkdir()
            right.mkdir()
            payload = b"a" * 65536
            (left / "same").write_bytes(payload)
            (right / "same").write_bytes(payload)
            (left / "hardlink").hardlink_to(left / "same")
            (right / "small").write_bytes(b"a" * 10)
            (right / "link").symlink_to(left / "same")
            result = footprint.measure(left, right)
            self.assertEqual(result["duplicate_bytes"], result["left"]["effective_bytes"])
            self.assertEqual(len(result["duplicate_pairs"]), 1)
            self.assertEqual(result["roots"][0]["effective_bytes"], len(payload))

    def test_zero_threshold_allows_small_duplicate_and_missing_root_is_zero(self):
        with tempfile.TemporaryDirectory() as directory:
            left = Path(directory) / "left"
            left.mkdir()
            right = Path(directory) / "missing"
            (left / "tiny").write_bytes(b"x")
            result = footprint.measure(left, right, 0)
            self.assertEqual(result["roots"][1]["file_count"], 0)
            self.assertGreater(result["total"]["effective_bytes"], 0)

    def test_hardlink_shared_by_roots_is_counted_once_in_total(self):
        with tempfile.TemporaryDirectory() as directory:
            left, right = Path(directory) / "left", Path(directory) / "right"
            left.mkdir()
            right.mkdir()
            source = left / "source"
            source.write_bytes(b"shared")
            (right / "same-inode").hardlink_to(source)
            result = footprint.measure(left, right, 0)
            self.assertEqual(result["total"]["effective_bytes"], result["roots"][0]["effective_bytes"])
            self.assertEqual(result["duplicate_bytes"], 0)

    def test_shared_inode_does_not_consume_a_distinct_duplicate_pair(self):
        with tempfile.TemporaryDirectory() as directory:
            left, right = Path(directory) / "left", Path(directory) / "right"
            left.mkdir()
            right.mkdir()
            shared = left / "shared"
            shared.write_bytes(b"same-content")
            (right / "shared-link").hardlink_to(shared)
            (left / "independent").write_bytes(b"same-content")
            (right / "independent").write_bytes(b"same-content")
            result = footprint.measure(left, right, 0)
            self.assertEqual(len(result["duplicate_pairs"]), 1)
            self.assertEqual(result["duplicate_pairs"][0]["left"].split("/")[-1], "independent")

    def test_sparse_files_use_allocated_bytes_and_thresholds(self):
        with tempfile.TemporaryDirectory() as directory:
            left, right = Path(directory) / "left", Path(directory) / "right"
            left.mkdir()
            right.mkdir()
            for root in (left, right):
                with (root / "sparse").open("wb") as stream:
                    stream.truncate(1024 * 1024)
            result = footprint.measure(left, right, 0)
            self.assertEqual(result["duplicate_bytes"], 0)
            self.assertEqual(result["duplicate_pairs"][0]["bytes"], 0)

    def test_cli_emits_json_and_rejects_negative_threshold(self):
        with tempfile.TemporaryDirectory() as directory:
            left, right = Path(directory) / "left", Path(directory) / "right"
            left.mkdir()
            right.mkdir()
            command = [sys.executable, str(ROOT / "scripts/maintenance/verification_footprint.py"),
                       str(left), str(right), "--min-size", "0"]
            result = subprocess.run(command, capture_output=True, text=True, check=False)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(json.loads(result.stdout)["duplicate_bytes"], 0)
            failed = subprocess.run(command[:-1] + ["-1"], capture_output=True, text=True, check=False)
            self.assertNotEqual(failed.returncode, 0)


if __name__ == "__main__":
    unittest.main()
