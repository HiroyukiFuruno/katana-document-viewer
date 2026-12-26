import json
from pathlib import Path
import tempfile
import subprocess
import os
from unittest.mock import patch
from scripts.release import sidebar_enoent_regression as regression
from scripts.release.sidebar_input_regression import verify_missing_input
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

    def test_explicit_error_matches_only_the_failed_creation_at_the_clicked_path(self):
        path = Path('/tmp/sidebar-file-click.png')
        stderr = f'operation=create-png output_path={path} source=No such file or directory (os error 2)'
        trace = f'openat(AT_FDCWD, "{path}", O_WRONLY|O_CREAT|O_TRUNC|O_CLOEXEC, 0666) = -1 ENOENT (No such file or directory)'
        failed = subprocess.CompletedProcess([], 1, '', stderr)
        regression.verify_failure(path, failed, trace)
        for old, new in (("ENOENT", "EACCES"), ("click", "hover"), ("O_CREAT", "O_RDONLY")):
            with self.assertRaisesRegex(ValueError, "openat"):
                regression.verify_failure(path, failed, trace.replace(old, new))
        with self.assertRaisesRegex(ValueError, "unexpected sidebar"):
            regression.verify_failure(path, subprocess.CompletedProcess([], 0, '', stderr), trace)
        with self.assertRaisesRegex(ValueError, "unexpected sidebar"):
            regression.verify_failure(path, subprocess.CompletedProcess([], 1, '', 'os error 2'), trace)

    def test_no_sidebar_window_on_a_local_desktop(self):
        with patch.dict(os.environ, {"DISPLAY": ":0"}, clear=True):
            with self.assertRaisesRegex(RuntimeError, "hosted Linux"):
                regression.main(Path("no-binary"))

    def test_input_loss_requires_a_matching_lookup_before_and_after(self):
        path = Path("/tmp/fixtures/katana/sample_basic.md")
        message = f'FixtureIoError {{ operation: "metadata", path: "{path}", source: NotFound }}'
        failure = subprocess.CompletedProcess([], 1, "", message)
        lookup = f'statx(AT_FDCWD, "{path}", AT_STATX_SYNC_AS_STAT, STATX_ALL, 0xffff) = '
        found, missing = lookup + "0", lookup + "-1 ENOENT"
        trace = found + "\n" + missing
        self.assertEqual(verify_missing_input(path, failure, trace), "statx")
        for wrong in (missing, found, missing + "\n" + found, trace.replace("ENOENT", "EACCES"),
                      found + "\n" + missing.replace("sample_basic.md", "other.md")):
            with self.assertRaisesRegex(ValueError, "successful lookup"):
                verify_missing_input(path, failure, wrong)
        for other in (subprocess.CompletedProcess([], 0, "", message),
                      subprocess.CompletedProcess([], 1, "", message.replace("metadata", "read"))):
            with self.assertRaisesRegex(ValueError, "unexpected sidebar"):
                verify_missing_input(path, other, trace)

    def test_capture_cannot_claim_success_with_changed_or_missing_input(self):
        with tempfile.TemporaryDirectory() as root:
            receipt = Path(root) / "diagnostic.json"
            path = Path(root) / "sample_basic.md"

            def event(phase, status=0):
                return {"phase": phase, "exit_status": status, "outputs": [], "inputs": [file_record(path)]}

            path.write_bytes(b"original")
            start = event("preflight")
            append_record(receipt, start)
            append_record(receipt, event("exit"))
            path.write_bytes(b"replaced")
            for remove in (False, True):
                if remove:
                    path.unlink()
                append_record(receipt, start)
                with self.assertRaisesRegex(ValueError, "missing or changed"):
                    append_record(receipt, event("exit"))
                append_record(receipt, start)
                append_record(receipt, event("exit", 23))
                result = json.loads(receipt.read_text())["events"][-1]
                self.assertEqual(result["missing_or_changed_inputs"], [str(path.resolve())])
                self.assertEqual(result["exit_status"], 23)

    def test_large_capture_rejects_truncation_after_valid_dimensions(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "sidebar.png"
            path.write_bytes(bytes.fromhex("89504e470d0a1a0a0000000d4948445200000800000005d8"))
            with self.assertRaisesRegex(ValueError, "incomplete large sidebar frame"):
                regression.verify_frame(path)
