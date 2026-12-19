from __future__ import annotations

import json
import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import scripts.release.collect_sidebar_diagnostics as diagnostics


class SidebarDiagnosticsTests(unittest.TestCase):
    def test_records_missing_binary_and_parent_before_build(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            diagnostic = root / "diagnostics.json"
            output = root / "missing" / "sidebar.png"
            self.assertEqual(
                diagnostics.main(
                    [
                        "--diagnostic",
                        str(diagnostic),
                        "--phase",
                        "preflight",
                        "--exit-status",
                        "0",
                        "--binary",
                        str(root / "target/release/kdv-storybook"),
                        "--cargo-lock",
                        str(root / "Cargo.lock"),
                        "--trace",
                        str(root / "trace"),
                        "--source-id",
                        "fixture-source",
                        "--output-path",
                        str(output),
                    ]
                ),
                0,
            )
            event = json.loads(diagnostic.read_text(encoding="utf-8"))["events"][0]
            self.assertFalse(event["binary"]["exists"])
            self.assertFalse(event["cargo_lock"]["exists"])
            self.assertFalse(event["strace"]["exists"])
            self.assertFalse(event["outputs"][0]["parent"]["exists"])
            self.assertEqual(event["source_identifier"], "fixture-source")

    def test_appends_exit_record_with_hashes_and_trace_path(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            binary = root / "kdv-storybook"
            lock = root / "Cargo.lock"
            trace = root / "sidebar.trace"
            output = root / "sidebar.png"
            receipt = root / "receipt.json"
            for path, value in (
                (binary, b"binary"),
                (lock, b"lock"),
                (trace, b"trace"),
                (output, b"png"),
                (receipt, b"receipt"),
            ):
                path.write_bytes(value)
            args = [
                "--diagnostic",
                str(root / "diagnostics.json"),
                "--phase",
                "preflight",
                "--exit-status",
                "0",
                "--binary",
                str(binary),
                "--cargo-lock",
                str(lock),
                "--trace",
                str(trace),
                "--trace-enabled",
                "--receipt",
                str(receipt),
                "--output-path",
                str(output),
            ]
            self.assertEqual(diagnostics.main(args), 0)
            args[args.index("--phase") + 1] = "exit"
            args[args.index("--exit-status") + 1] = "1"
            self.assertEqual(diagnostics.main(args), 0)
            events = json.loads((root / "diagnostics.json").read_text(encoding="utf-8"))["events"]
            self.assertEqual([event["phase"] for event in events], ["preflight", "exit"])
            self.assertEqual(events[1]["exit_status"], 1)
            self.assertEqual(events[1]["binary"]["sha256"], diagnostics.sha256(binary))
            self.assertEqual(events[1]["cargo_lock"]["sha256"], diagnostics.sha256(lock))
            self.assertTrue(events[1]["strace"]["exists"])

    def test_recipe_exit_trap_preserves_fake_cargo_status(self) -> None:
        just = shutil.which("just")
        if just is None:
            self.skipTest("just is required")
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            fake_cargo = root / "fake-cargo"
            fake_cargo.write_text("#!/bin/sh\nexit 23\n", encoding="utf-8")
            fake_cargo.chmod(0o755)
            binary = root / "kdv-storybook"
            binary.write_bytes(b"fake binary")
            lock = root / "Cargo.lock"
            lock.write_bytes(b"fake lock")
            diagnostic = root / "sidebar-diagnostic.json"
            environment = os.environ.copy()
            environment.update(
                {
                    "RTK": "",
                    "CARGO": str(fake_cargo),
                    "KDV_SIDEBAR_BINARY": str(binary),
                    "KDV_SIDEBAR_DIAGNOSTIC": str(diagnostic),
                    "KDV_SIDEBAR_FILE_TRACE": "",
                }
            )
            result = subprocess.run(
                [just, "--justfile", "Justfile", "storybook-window-sidebar-large-screenshot-smoke"],
                cwd=Path(__file__).resolve().parents[2],
                env=environment,
                capture_output=True,
                text=True,
            )
            self.assertEqual(result.returncode, 23, result.stdout + result.stderr)
            events = json.loads(diagnostic.read_text(encoding="utf-8"))["events"]
            self.assertEqual([event["phase"] for event in events], ["preflight", "exit"])
            self.assertEqual(events[-1]["exit_status"], 23)
            self.assertFalse(events[-1]["strace"]["enabled"])
            self.assertFalse(events[-1]["strace"]["exists"])

    def test_source_identifier_falls_back_to_git_and_dirty_state(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            diagnostic = root / "diagnostics.json"
            with mock.patch.dict(os.environ, {"GITHUB_SHA": ""}, clear=False):
                record = diagnostics.collect(
                    type(
                        "Args",
                        (),
                        {
                            "phase": "preflight",
                            "exit_status": 0,
                            "source_id": None,
                            "binary": root / "binary",
                            "cargo_lock": root / "Cargo.lock",
                            "receipt": None,
                            "trace": root / "trace",
                            "trace_enabled": False,
                            "output_path": [root / "output.png"],
                        },
                    )()
                )
            self.assertTrue(record["source_identifier"].startswith(("git:", "unavailable")))

    def test_hash_read_permission_error_is_recorded_without_failing_collection(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            binary = root / "binary"
            binary.write_bytes(b"binary")
            args = type(
                "Args",
                (),
                {
                    "phase": "preflight",
                    "exit_status": 0,
                    "source_id": "fixture-source",
                    "binary": binary,
                    "cargo_lock": root / "Cargo.lock",
                    "receipt": None,
                    "trace": root / "trace",
                    "trace_enabled": False,
                    "output_path": [root / "output.png"],
                },
            )()
            with mock.patch.object(diagnostics, "sha256", side_effect=PermissionError("denied")):
                record = diagnostics.collect(args)
            self.assertTrue(record["binary"]["exists"])
            self.assertIsNone(record["binary"]["sha256"])
            self.assertIn("denied", record["binary"]["sha256_error"])


if __name__ == "__main__":
    unittest.main()
