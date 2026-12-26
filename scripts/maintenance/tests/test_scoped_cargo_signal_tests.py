import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time
import unittest

from test_scoped_cargo_support import ScopedCargoTestBase, SCRIPT


class ScopedCargoSignalTests(ScopedCargoTestBase):
    @unittest.skipUnless(os.name == "posix", "SIGTERM forwarding is POSIX-specific")
    def test_sigterm_keeps_output_until_cargo_child_exits(self):
        with tempfile.TemporaryDirectory() as directory:
            workspace = Path(directory)
            root = workspace / "scoped"
            root.mkdir()
            fixture = self.make_fixture(workspace)
            receipt = workspace / "terminated.json"
            marker = workspace / "cargo-child-alive"
            args = [sys.executable, str(SCRIPT), "--root", str(root), "--receipt", str(receipt), "--", "build", "--offline", "--manifest-path", str(fixture / "Cargo.toml")]
            process = subprocess.Popen(args, env={**os.environ, "KDV_FIXTURE_SLEEP": "5", "KDV_FIXTURE_MARKER": str(marker), "KDV_FIXTURE_IGNORE_TERM": "1"}, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, text=True)
            try:
                self.wait_for_children(root, 1, process)
                # エミュレーション環境では初回コンパイルが10秒を超える。
                deadline = time.monotonic() + 30
                while not marker.exists() and process.poll() is None and time.monotonic() < deadline:
                    time.sleep(0.02)
                self.assertTrue(marker.exists(), f"the real cargo child did not reach the hold point; wrapper exit={process.poll()}")
                process.send_signal(signal.SIGTERM)
                time.sleep(0.05)
                self.assertIsNone(process.poll(), "wrapper must wait for its child before cleanup")
                self.assertEqual(len(self.child_directories(root)), 1)
                self.assertEqual(process.wait(timeout=15), 128 + signal.SIGTERM)
                self.assertEqual(self.child_directories(root), [])
                self.assertTrue(receipt.exists())
            finally:
                if process.poll() is None:
                    process.kill()
                    process.wait(timeout=5)

    @unittest.skipUnless(os.name == "posix", "SIGINT forwarding is POSIX-specific")
    def test_sigint_keeps_output_until_real_cargo_child_exits(self):
        self.assert_signal_keeps_output_until_child_exits(signal.SIGINT, "KDV_FIXTURE_IGNORE_INT")

    @unittest.skipUnless(os.name == "posix", "SIGHUP forwarding is POSIX-specific")
    def test_sighup_keeps_output_until_real_cargo_child_exits(self):
        self.assert_signal_keeps_output_until_child_exits(signal.SIGHUP, "KDV_FIXTURE_IGNORE_HUP")

    @unittest.skipUnless(os.name == "posix", "lease recovery is POSIX-specific")
    def test_killed_parent_is_reaped_only_after_its_child_exits(self):
        with tempfile.TemporaryDirectory() as directory:
            workspace = Path(directory)
            root = workspace / "scoped"
            root.mkdir()
            fixture = self.make_fixture(workspace)
            marker = workspace / "child-alive"
            release = workspace / "release-child"
            args = [sys.executable, str(SCRIPT), "--root", str(root), "--receipt", str(workspace / "killed.json"), "--", "build", "--offline", "--manifest-path", str(fixture / "Cargo.toml")]
            process = subprocess.Popen(args, env={**os.environ, "KDV_FIXTURE_RELEASE": str(release), "KDV_FIXTURE_MARKER": str(marker)}, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            try:
                old = self.wait_for_children(root, 1, process)[0]
                deadline = time.monotonic() + 10
                while not marker.exists() and time.monotonic() < deadline:
                    time.sleep(0.02)
                self.assertTrue(marker.exists())
                process.kill()
                process.wait(timeout=5)
                first = self.invoke(root, workspace / "first.json", fixture)
                self.assertEqual(first.returncode, 0, first.stderr)
                self.assertTrue(old.exists(), "running child still owns the output")
                release.touch()
                deadline = time.monotonic() + 10
                while old.exists() and time.monotonic() < deadline:
                    time.sleep(0.5)
                    result = self.invoke(root, workspace / f"retry-{time.monotonic_ns()}.json", fixture)
                    self.assertEqual(result.returncode, 0, result.stderr)
                self.assertFalse(old.exists(), "abandoned output must eventually be reclaimed")
            finally:
                release.touch()
                if process.poll() is None:
                    process.kill()
                    process.wait(timeout=5)
