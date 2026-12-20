import json
from pathlib import Path
import tempfile
import unittest

from scripts.release.collect_sidebar_diagnostics import append_record, file_record, output_record


class SidebarOutputFreshness(unittest.TestCase):
    def test_enabled_trace_must_change_and_failure_keeps_original_status(self):
        with tempfile.TemporaryDirectory() as root:
            directory = Path(root)
            receipt = directory / "diagnostic.json"
            trace = directory / "sidebar.trace"
            trace.write_bytes(b"first")
            base = {"phase": "preflight", "exit_status": 0,
                    "outputs": [], "strace": {**file_record(trace), "enabled": True}}
            append_record(receipt, base)
            stale = {"phase": "exit", "exit_status": 23,
                     "outputs": [], "strace": {**file_record(trace), "enabled": True}}
            append_record(receipt, stale)
            event = json.loads(receipt.read_text())["events"][-1]
            self.assertFalse(event["strace"]["fresh"])
            self.assertEqual(event["exit_status"], 23)
            trace.touch()
            for changed in ({"enabled": False}, {"path": "different", "sha256": "other"}, {}):
                append_record(receipt, base)
                current = {"phase": "exit", "exit_status": 0, "outputs": [],
                           "strace": {**file_record(trace), "enabled": True, **changed}}
                with self.assertRaisesRegex(ValueError, "strace was not refreshed"):
                    append_record(receipt, current)
            append_record(receipt, base)
            trace.write_bytes(b"other")
            append_record(receipt, {"phase": "exit", "exit_status": 0, "outputs": [],
                                    "strace": {**file_record(trace), "enabled": True}})
            self.assertTrue(json.loads(receipt.read_text())["events"][-1]["strace"]["fresh"])

    def test_success_with_missing_enabled_trace_is_rejected(self):
        with tempfile.TemporaryDirectory() as root:
            directory = Path(root)
            receipt = directory / "diagnostic.json"
            trace = directory / "sidebar.trace"
            base = {"phase": "preflight", "exit_status": 0,
                    "outputs": [], "strace": {**file_record(trace), "enabled": True}}
            append_record(receipt, base)
            current = {"phase": "exit", "exit_status": 0,
                       "outputs": [], "strace": {**file_record(trace), "enabled": True}}
            with self.assertRaisesRegex(ValueError, "strace was not refreshed"):
                append_record(receipt, current)

    def test_every_output_must_be_rewritten_even_after_a_successful_exit(self):
        with tempfile.TemporaryDirectory() as root:
            directory = Path(root)
            receipt = directory / "diagnostic.json"
            paths = [directory / f"sidebar{suffix}.png" for suffix in
                     ("", "-file-hover", "-file-click", "-settings-hover", "-settings-click")]

            def record(phase, status=0):
                append_record(receipt, {"phase": phase, "exit_status": status,
                                        "outputs": [output_record(path) for path in paths]})

            def rewrite(path):
                replacement = path.with_suffix(".new")
                replacement.write_bytes(b"same capture")
                replacement.replace(path)

            for path in paths:
                rewrite(path)
            for stale in paths:
                with self.subTest(path=stale):
                    record("preflight")
                    for path in paths:
                        if path != stale:
                            rewrite(path)
                    with self.assertRaisesRegex(ValueError, "not refreshed"):
                        record("exit")
                    event = json.loads(receipt.read_text())["events"][-1]
                    self.assertEqual(event["missing_or_stale_outputs"], [str(stale.resolve())])
            record("preflight")
            for path in paths:
                rewrite(path)
            record("exit")
            record("preflight")
            record("exit", 23)
            self.assertEqual(json.loads(receipt.read_text())["events"][-1]["exit_status"], 23)
