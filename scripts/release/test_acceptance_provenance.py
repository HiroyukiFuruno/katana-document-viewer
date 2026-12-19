from __future__ import annotations

import json
import os
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path


SCRIPT = Path(__file__).with_name("acceptance_provenance.py")


class AcceptanceProvenanceTests(unittest.TestCase):
    def run_tool(self, *args: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run([sys.executable, os.fspath(SCRIPT), *args], text=True, capture_output=True)

    def test_begin_finish_verify_and_source_change(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source, binary, image, receipt = (root / name for name in ("source.rs", "app", "shot.png", "receipt.json"))
            source.write_text("fn main() {}", encoding="utf-8")
            begin = self.run_tool("begin", "--receipt", str(receipt), "--source", str(source))
            self.assertEqual(begin.returncode, 0, begin.stderr)
            time.sleep(0.002)
            binary.write_bytes(b"binary")
            image.write_bytes(b"png")
            duplicate = self.run_tool("finish", "--receipt", str(receipt), "--binary", str(binary), "--image", str(binary))
            self.assertNotEqual(duplicate.returncode, 0)
            source_as_image = self.run_tool("finish", "--receipt", str(receipt), "--binary", str(binary), "--image", str(source))
            self.assertNotEqual(source_as_image.returncode, 0)
            finish = self.run_tool("finish", "--receipt", str(receipt), "--binary", str(binary), "--image", str(image))
            self.assertEqual(finish.returncode, 0, finish.stderr)
            self.assertEqual(self.run_tool("verify", "--receipt", str(receipt)).returncode, 0)
            record = json.loads(receipt.read_text(encoding="utf-8"))
            record["images"][0]["path"] = record["binary"][0]["path"]
            receipt.write_text(json.dumps(record), encoding="utf-8")
            self.assertNotEqual(self.run_tool("verify", "--receipt", str(receipt)).returncode, 0)
            record["images"][0]["path"] = str(image.resolve())
            receipt.write_text(json.dumps(record), encoding="utf-8")
            source.write_text("changed", encoding="utf-8")
            changed = self.run_tool("verify", "--receipt", str(receipt))
            self.assertNotEqual(changed.returncode, 0)

    def test_old_artifact_and_changed_binary_are_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source, binary, image, receipt = (root / name for name in ("source", "binary", "image", "r.json"))
            for path in (source, binary, image):
                path.write_bytes(b"x")
            self.assertEqual(self.run_tool("begin", "--receipt", str(receipt), "--source", str(source)).returncode, 0)
            finish = self.run_tool("finish", "--receipt", str(receipt), "--binary", str(binary), "--image", str(image))
            self.assertNotEqual(finish.returncode, 0)
            time.sleep(0.002)
            binary.write_bytes(b"new binary")
            image.write_bytes(b"new image")
            self.assertEqual(self.run_tool("finish", "--receipt", str(receipt), "--binary", str(binary), "--image", str(image)).returncode, 0)
            binary.write_bytes(b"tampered")
            self.assertNotEqual(self.run_tool("verify", "--receipt", str(receipt)).returncode, 0)

    def test_empty_duplicate_and_malformed_inputs_are_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source, receipt = root / "source", root / "receipt.json"
            source.write_bytes(b"source")
            self.assertNotEqual(self.run_tool("begin", "--receipt", str(receipt), "--source", "").returncode, 0)
            self.assertNotEqual(self.run_tool("begin", "--receipt", str(receipt), "--source", str(source), "--source", str(source)).returncode, 0)
            receipt.write_text("[]", encoding="utf-8")
            malformed = self.run_tool("verify", "--receipt", str(receipt))
            self.assertNotEqual(malformed.returncode, 0)
            self.assertNotIn("Traceback", malformed.stderr)

    def test_schema_requires_sources_times_and_cross_category_unique_paths(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            receipt = root / "receipt.json"
            base = {"schema_version": 1, "state": "finished", "begin_ns": 1, "finished_ns": 2,
                    "sources": [], "binary": [], "images": []}
            receipt.write_text(json.dumps(base), encoding="utf-8")
            self.assertNotEqual(self.run_tool("verify", "--receipt", str(receipt)).returncode, 0)
            base["sources"] = [{"path": str(root / "source"), "sha256": "x", "size": 1, "mtime_ns": 1, "inode": 1}]
            (root / "source").write_bytes(b"x")
            base.pop("begin_ns")
            receipt.write_text(json.dumps(base), encoding="utf-8")
            bad_time = self.run_tool("verify", "--receipt", str(receipt))
            self.assertNotEqual(bad_time.returncode, 0)
            base["begin_ns"] = "1"
            receipt.write_text(json.dumps(base), encoding="utf-8")
            self.assertNotEqual(self.run_tool("verify", "--receipt", str(receipt)).returncode, 0)


if __name__ == "__main__":
    unittest.main()
