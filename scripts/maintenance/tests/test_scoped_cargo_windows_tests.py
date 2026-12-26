import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
from types import SimpleNamespace
import unittest

from test_scoped_cargo_support import ScopedCargoTestBase, SCRIPT
import scoped_cargo_process_lifecycle as lifecycle
import scoped_cargo_windows as windows


class ScopedCargoWindowsTests(ScopedCargoTestBase):
    def test_windows_drain_checks_capacity_before_and_after_process_exit(self):
        drain = lifecycle.drain_windows_job
        states = iter([1, 0])
        observed = []
        api = SimpleNamespace(active_processes=lambda _job: next(states))
        self.assertEqual(drain(api, None, 1, 1, observed.append), (0, False, None))
        self.assertEqual(observed, [1, 0])

    @unittest.skipUnless(os.name == "nt", "Windows Job Objects are required")
    def test_windows_job_tracks_live_and_exited_process(self):
        api = windows
        with tempfile.TemporaryDirectory() as directory:
            gate = Path(directory) / "gate"
            job = api.create_job()
            child = subprocess.Popen([
                sys.executable, "-c",
                "import pathlib,sys,time; gate=pathlib.Path(sys.argv[1]); "
                "exec('while not gate.exists():\\n time.sleep(0.01)')", str(gate),
            ])
            try:
                api.assign(job, child._handle)
                self.assertGreaterEqual(api.active_processes(job), 1)
                gate.touch()
                self.assertEqual(child.wait(timeout=10), 0)
                before_close = api.active_processes(job)
                closed_at = time.monotonic()
                child._handle.Close()
                deadline = time.monotonic() + 5
                while api.active_processes(job) and time.monotonic() < deadline:
                    time.sleep(0.05)
                print(f"job accounting: pid={child.pid} before_close={before_close} after_close={api.active_processes(job)} elapsed_ms={(time.monotonic() - closed_at) * 1000:.0f}", flush=True)
                self.assertEqual(api.active_processes(job), 0)
            finally:
                if child.poll() is None:
                    child.kill()
                    child.wait(timeout=5)
                api.close(job)

    @unittest.skipUnless(os.name == "nt", "Windows Job Objects are required")
    def test_windows_killed_parent_is_reaped_after_job_terminates(self):
        with tempfile.TemporaryDirectory() as directory:
            workspace = Path(directory)
            root = workspace / "scoped"
            root.mkdir()
            fixture = self.make_fixture(workspace)
            marker = workspace / "child-alive"
            args = [sys.executable, str(SCRIPT), "--root", str(root), "--receipt", str(workspace / "killed.json"), "--", "build", "--offline", "--manifest-path", str(fixture / "Cargo.toml")]
            process = subprocess.Popen(args, env={**os.environ, "KDV_FIXTURE_SLEEP": "15", "KDV_FIXTURE_MARKER": str(marker)}, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            try:
                old = self.wait_for_children(root, 1, process)[0]
                deadline = time.monotonic() + 20
                child_pid = None
                while child_pid is None and time.monotonic() < deadline:
                    try:
                        child_pid = int(marker.read_text(encoding="utf-8"))
                    except (OSError, ValueError):
                        pass
                    time.sleep(0.05)
                self.assertIsNotNone(child_pid, "build child did not report its process ID")
                process.kill()
                process.wait(timeout=5)
                exited = windows.owner_pid_exited
                deadline = time.monotonic() + 20
                while not exited(child_pid) and time.monotonic() < deadline:
                    time.sleep(0.05)
                self.assertTrue(exited(child_pid), "the Windows job must terminate its build child")
                deadline = time.monotonic() + 20
                while old.exists() and time.monotonic() < deadline:
                    result = self.invoke(root, workspace / f"retry-{time.monotonic_ns()}.json", fixture)
                    self.assertEqual(result.returncode, 0, result.stderr)
                    time.sleep(0.2)
                self.assertFalse(old.exists())
            finally:
                if process.poll() is None:
                    process.kill()
                    process.wait(timeout=5)

    @unittest.skipUnless(os.name == "nt", "Windows Job Objects are required")
    def test_windows_timeout_terminates_build_child(self):
        with tempfile.TemporaryDirectory() as directory:
            workspace = Path(directory)
            root = workspace / "scoped"
            root.mkdir()
            fixture = self.make_fixture(workspace)
            marker = workspace / "child-alive"
            release = workspace / "release-child"
            args = [sys.executable, str(SCRIPT), "--root", str(root), "--receipt", str(workspace / "timeout.json"), "--", "build", "--offline", "--manifest-path", str(fixture / "Cargo.toml")]
            try:
                with self.assertRaisesRegex(AssertionError, "scoped Cargo timed out"):
                    self.run_scoped(args, root, {**os.environ, "KDV_FIXTURE_RELEASE": str(release), "KDV_FIXTURE_MARKER": str(marker)}, timeout=20)
                self.assertTrue(marker.exists(), "build child did not reach its hold point")
                child_pid = int(marker.read_text(encoding="utf-8"))
                exited = windows.owner_pid_exited
                deadline = time.monotonic() + 10
                while not exited(child_pid) and time.monotonic() < deadline:
                    time.sleep(0.05)
                self.assertTrue(exited(child_pid), "timed-out wrapper must terminate its build child")
            finally:
                release.touch()
