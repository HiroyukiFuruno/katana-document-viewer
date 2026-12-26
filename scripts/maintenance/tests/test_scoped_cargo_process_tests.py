import json
import contextlib
import io
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time
from types import SimpleNamespace
import unittest
from unittest import mock

from test_scoped_cargo_support import ScopedCargoTestBase, SCRIPT
import scoped_cargo_process_lifecycle as lifecycle


class ScopedCargoProcessTests(ScopedCargoTestBase):
    @unittest.skipUnless(os.name == "posix", "POSIX process groups are required")
    def test_live_descendant_times_out_without_deleting_its_output(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            cargo = root / "cargo"
            cargo.write_text(
                "#!/usr/bin/env python3\n"
                "import os, pathlib, subprocess\n"
                "target = pathlib.Path(os.environ['CARGO_TARGET_DIR'])\n"
                "target.mkdir()\n"
                "(target / 'output').write_bytes(b'kept')\n"
                "if os.environ.get('KDV_SPAWN_CHILD'):\n"
                "    child = subprocess.Popen(['sleep', '30'], stdin=subprocess.DEVNULL, "
                "stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)\n"
                "    pathlib.Path(os.environ['KDV_CHILD_PID']).write_text(str(child.pid))\n",
                encoding="utf-8",
            )
            cargo.chmod(0o755)
            child_pid_path = root / "child.pid"
            env = os.environ.copy()
            env.update(PATH=f"{root}{os.pathsep}{env['PATH']}", KDV_SPAWN_CHILD="1", KDV_CHILD_PID=str(child_pid_path))
            receipt = root / "first.json"
            command = [sys.executable, "-c", "import pathlib,sys; sys.path.insert(0, str(pathlib.Path(sys.argv.pop(1)).parent)); import scoped_cargo_cli; scoped_cargo_cli.JOB_DRAIN_TIMEOUT_SECONDS=0.2; sys.exit(scoped_cargo_cli.main())", str(SCRIPT), "--root", str(root / "scoped"), "--receipt", str(receipt), "--", "check"]
            try:
                result = subprocess.run(command, env=env, capture_output=True, text=True, timeout=10)
                self.assertEqual(result.returncode, 1, result.stderr)
                report = json.loads(receipt.read_text(encoding="utf-8"))
                self.assertTrue(report["cleanup_timeout"])
                self.assertEqual(report["active_processes"], -1)
                self.assertIn("could not be verified", report["cleanup_error"])
                self.assertGreater(report["retained_bytes"], 0)
                output = next((root / "scoped").glob("kdv-cargo-*/target/output"))
                self.assertEqual(output.read_bytes(), b"kept")
                marker = json.loads((output.parent.parent / ".kdv-scoped-cargo.json").read_text(encoding="utf-8"))
                os.kill(int(child_pid_path.read_text(encoding="utf-8")), signal.SIGTERM)
                child_pid_path.unlink()
                group_alive = lifecycle.group_is_alive
                deadline = time.monotonic() + 5
                while group_alive(marker["process_group"]) and time.monotonic() < deadline:
                    time.sleep(0.05)
                self.assertFalse(group_alive(marker["process_group"]))
                env.pop("KDV_SPAWN_CHILD")
                command[command.index(str(receipt))] = str(root / "second.json")
                retry = subprocess.run(command, env=env, capture_output=True, text=True, timeout=10)
                self.assertEqual(retry.returncode, 0, retry.stderr)
                self.assertFalse(output.exists())
            finally:
                if child_pid_path.exists():
                    try:
                        os.kill(int(child_pid_path.read_text(encoding="utf-8")), signal.SIGTERM)
                    except ProcessLookupError:
                        pass

    def test_job_exit_wait_is_bounded(self):
        wait = lifecycle.wait_for_job_exit
        self.assertEqual(wait(lambda: 0, 0), 0)
        started = time.monotonic()
        self.assertEqual(wait(lambda: 2, 0.05), 2)
        self.assertLess(time.monotonic() - started, 1.0)

    def test_job_drain_errors_preserve_unknown_ownership(self):
        drain = lifecycle.drain_windows_job
        def fail(_job):
            raise OSError("query failed")
        query_error = SimpleNamespace(active_processes=fail)
        with contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(drain(query_error, None, 0, 0), (-1, True, "query failed"))
        def terminate(_job, _code):
            raise OSError("terminate failed")
        termination_error = SimpleNamespace(active_processes=lambda _job: 1, terminate=terminate)
        with contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(drain(termination_error, None, 0, 0), (-1, True, "terminate failed"))

    def test_linux_process_snapshot_handles_state_and_invalid_stat(self):
        snapshot = lifecycle.process_snapshot
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "123").mkdir()
            stat = root / "123" / "stat"
            stat.write_text("123 (name with spaces) Z 1 42 0\n", encoding="utf-8")
            with mock.patch.dict(snapshot.__globals__, {"sys": SimpleNamespace(platform="linux"), "Path": lambda _: root}):
                self.assertEqual(snapshot(), [(123, 42, "Z")])
                stat.write_text("123 (invalid) Z\n", encoding="utf-8")
                self.assertIsNone(snapshot())

    @unittest.skipUnless(os.name == "posix", "POSIX process groups are required")
    def test_zombie_group_is_not_treated_as_running(self):
        guard = lifecycle.group_is_alive
        with mock.patch.object(os, "killpg"), mock.patch.dict(guard.__globals__, {"process_snapshot": lambda: [(10, 42, "Z")]}):
            self.assertFalse(guard(42))
        with mock.patch.object(os, "killpg"), mock.patch.dict(guard.__globals__, {"process_snapshot": lambda: [(10, 42, "Z"), (11, 42, "S")]}):
            self.assertTrue(guard(42))
        with mock.patch.object(os, "killpg"), mock.patch.dict(guard.__globals__, {"process_snapshot": lambda: None}):
            self.assertTrue(guard(42))
        with mock.patch.object(os, "killpg"), mock.patch.dict(guard.__globals__, {"process_snapshot": lambda: []}):
            self.assertTrue(guard(42))

    @unittest.skipUnless(os.name == "posix", "POSIX process state is required")
    def test_zombie_owner_is_not_treated_as_running(self):
        guard = lifecycle.process_is_alive
        with mock.patch.object(os, "kill"), mock.patch.dict(guard.__globals__, {"process_snapshot": lambda: [(42, 42, "Z")]}):
            self.assertFalse(guard(42))
        with mock.patch.object(os, "kill"), mock.patch.dict(guard.__globals__, {"process_snapshot": lambda: [(42, 42, "S")]}):
            self.assertTrue(guard(42))
        with mock.patch.object(os, "kill"), mock.patch.dict(guard.__globals__, {"process_snapshot": lambda: None}):
            self.assertTrue(guard(42))

    @unittest.skipUnless(sys.platform == "linux", "Linux process states are required")
    def test_linux_real_zombie_group_is_not_treated_as_running(self):
        guard = lifecycle.group_is_alive
        pid = os.fork()
        if pid == 0:
            os.setsid()
            os._exit(0)
        try:
            deadline = time.monotonic() + 5
            while time.monotonic() < deadline:
                stat = (Path("/proc") / str(pid) / "stat").read_text(encoding="utf-8")
                if stat.rsplit(") ", 1)[1].startswith("Z "):
                    break
                time.sleep(0.02)
            else:
                self.fail("child did not become a zombie")
            os.killpg(pid, 0)
            self.assertFalse(guard(pid))
        finally:
            os.waitpid(pid, 0)

    @unittest.skipUnless(os.name == "posix", "POSIX leases are required")
    def test_posix_drain_times_out_when_output_lease_is_held(self):
        drain = lifecycle.drain_posix_group
        with tempfile.TemporaryDirectory() as directory:
            lease = Path(directory) / "lease"
            ready = Path(directory) / "ready"
            lease.touch()
            child = subprocess.Popen([
                sys.executable, "-c",
                "import fcntl,pathlib,sys,time; f=open(sys.argv[1], 'r+'); "
                "fcntl.flock(f, fcntl.LOCK_SH); pathlib.Path(sys.argv[2]).touch(); time.sleep(30)",
                str(lease), str(ready),
            ])
            try:
                deadline = time.monotonic() + 5
                while not ready.exists() and time.monotonic() < deadline:
                    time.sleep(0.02)
                self.assertTrue(ready.exists(), "child did not acquire the lease")
                self.assertEqual(drain(lease, 99999999, 0.1), (None, -1, True))
            finally:
                child.terminate()
                child.wait(timeout=5)
            descriptor, active, timed_out = drain(lease, 99999999, 0.1)
            self.assertIsNotNone(descriptor)
            self.assertEqual((active, timed_out), (0, False))
            os.close(descriptor)
