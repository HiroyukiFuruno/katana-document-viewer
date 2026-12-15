import json
import contextlib
import io
import os
from pathlib import Path
import runpy
import signal
import subprocess
import sys
import tempfile
import time
from types import SimpleNamespace
import unittest
from unittest import mock


SCRIPT = Path(__file__).resolve().parents[1] / "scoped-cargo.py"


class ScopedCargoTest(unittest.TestCase):
    def test_windows_drain_checks_capacity_before_and_after_process_exit(self):
        drain = runpy.run_path(str(SCRIPT))["drain_windows_job"]
        states = iter([1, 0])
        observed = []
        api = SimpleNamespace(active_processes=lambda _job: next(states))
        self.assertEqual(drain(api, None, 1, 1, observed.append), (0, False, None))
        self.assertEqual(observed, [1, 0])

    @unittest.skipUnless(os.name == "nt", "Windows Job Objects are required")
    def test_windows_job_tracks_live_and_exited_process(self):
        api = runpy.run_path(str(SCRIPT.parent / "scoped_cargo_windows.py"))
        with tempfile.TemporaryDirectory() as directory:
            gate = Path(directory) / "gate"
            job = api["create_job"]()
            child = subprocess.Popen([
                sys.executable, "-c",
                "import pathlib,sys,time; gate=pathlib.Path(sys.argv[1]); "
                "exec('while not gate.exists():\\n time.sleep(0.01)')", str(gate),
            ])
            try:
                api["assign"](job, child._handle)
                self.assertGreaterEqual(api["active_processes"](job), 1)
                gate.touch()
                self.assertEqual(child.wait(timeout=10), 0)
                before_close = api["active_processes"](job)
                closed_at = time.monotonic()
                child._handle.Close()
                deadline = time.monotonic() + 5
                while api["active_processes"](job) and time.monotonic() < deadline:
                    time.sleep(0.05)
                print(f"job accounting: pid={child.pid} before_close={before_close} after_close={api['active_processes'](job)} elapsed_ms={(time.monotonic() - closed_at) * 1000:.0f}", flush=True)
                self.assertEqual(api["active_processes"](job), 0)
            finally:
                if child.poll() is None:
                    child.kill()
                    child.wait(timeout=5)
                api["close"](job)

    def test_capacity_limit_is_enforced_after_cargo_exits(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            fake_source = root / "fake-cargo.rs"
            fake_source.write_text(r'''
use std::{env, fs, process::{Command, Stdio}, thread, time::Duration};
fn main() {
    if env::args().nth(1).as_deref() == Some("late-child") {
        fs::write(env::var("KDV_CHILD_PID").unwrap(), std::process::id().to_string()).unwrap();
        thread::sleep(Duration::from_millis(500));
        let target = env::var("CARGO_TARGET_DIR").unwrap();
        fs::create_dir_all(&target).unwrap();
        fs::write(std::path::Path::new(&target).join("late-output"), vec![1u8; 1024 * 1024]).unwrap();
        thread::sleep(Duration::from_secs(30));
    } else {
        Command::new(env::current_exe().unwrap()).arg("late-child")
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    }
}
''', encoding="utf-8")
            fake_cargo = root / ("cargo.exe" if os.name == "nt" else "cargo")
            subprocess.run(["rustc", str(fake_source), "-o", str(fake_cargo)], check=True, capture_output=True, timeout=60)
            pid_path = root / "late.pid"
            env = os.environ.copy()
            env.update(PATH=f"{root}{os.pathsep}{env['PATH']}", KDV_CHILD_PID=str(pid_path))
            receipt = root / "receipt.json"
            command = [sys.executable, str(SCRIPT), "--root", str(root / "scoped"), "--receipt", str(receipt), "--limit-bytes", "65536", "--", "check"]
            try:
                result = subprocess.run(command, env=env, capture_output=True, text=True, timeout=20)
                self.assertEqual(result.returncode, 1, result.stderr)
                report = json.loads(receipt.read_text(encoding="utf-8"))
                self.assertTrue(report["limit_exceeded"])
                self.assertGreater(report["peak_bytes"], 65536)
                self.assertEqual(report["retained_bytes"], 0)
                pid = int(pid_path.read_text(encoding="utf-8"))
                if os.name == "nt":
                    exited = runpy.run_path(str(SCRIPT.parent / "scoped_cargo_windows.py"))["owner_pid_exited"]
                else:
                    alive = runpy.run_path(str(SCRIPT))["process_is_alive"]
                    exited = lambda value: not alive(value)
                deadline = time.monotonic() + 5
                while not exited(pid) and time.monotonic() < deadline:
                    time.sleep(0.05)
                self.assertTrue(exited(pid), "over-limit child must have exited")
                pid_path.unlink()
                self.assertFalse(list((root / "scoped").glob("kdv-cargo-*")))
            finally:
                if pid_path.exists():
                    pid = int(pid_path.read_text(encoding="utf-8"))
                    if os.name == "nt":
                        subprocess.run(["taskkill", "/PID", str(pid), "/F"], capture_output=True, timeout=5)
                    else:
                        try:
                            os.kill(pid, signal.SIGKILL)
                        except ProcessLookupError:
                            pass

    @unittest.skipUnless(os.name == "posix", "POSIX leases are required")
    def test_posix_drain_times_out_when_output_lease_is_held(self):
        drain = runpy.run_path(str(SCRIPT))["drain_posix_group"]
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
            command = [sys.executable, "-c", "import runpy,sys; f=runpy.run_path(sys.argv.pop(1))['main']; f.__globals__['JOB_DRAIN_TIMEOUT_SECONDS']=0.2; sys.exit(f())", str(SCRIPT), "--root", str(root / "scoped"), "--receipt", str(receipt), "--", "check"]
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
                group_alive = runpy.run_path(str(SCRIPT))["group_is_alive"]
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
        wait = runpy.run_path(str(SCRIPT))["wait_for_job_exit"]
        self.assertEqual(wait(lambda: 0, 0), 0)
        started = time.monotonic()
        self.assertEqual(wait(lambda: 2, 0.05), 2)
        self.assertLess(time.monotonic() - started, 1.0)

    def test_job_drain_errors_preserve_unknown_ownership(self):
        drain = runpy.run_path(str(SCRIPT))["drain_windows_job"]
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
        snapshot = runpy.run_path(str(SCRIPT))["process_snapshot"]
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
        guard = runpy.run_path(str(SCRIPT))["group_is_alive"]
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
        guard = runpy.run_path(str(SCRIPT))["process_is_alive"]
        with mock.patch.object(os, "kill"), mock.patch.dict(guard.__globals__, {"process_snapshot": lambda: [(42, 42, "Z")]}):
            self.assertFalse(guard(42))
        with mock.patch.object(os, "kill"), mock.patch.dict(guard.__globals__, {"process_snapshot": lambda: [(42, 42, "S")]}):
            self.assertTrue(guard(42))
        with mock.patch.object(os, "kill"), mock.patch.dict(guard.__globals__, {"process_snapshot": lambda: None}):
            self.assertTrue(guard(42))

    @unittest.skipUnless(sys.platform == "linux", "Linux process states are required")
    def test_linux_real_zombie_group_is_not_treated_as_running(self):
        guard = runpy.run_path(str(SCRIPT))["group_is_alive"]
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

    def test_allocation_counts_hardlinks_once(self):
        allocated_bytes = runpy.run_path(str(SCRIPT))["allocated_bytes"]
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            original = root / "original"
            original.write_bytes(b"x" * 8192)
            before = allocated_bytes(root)
            try:
                os.link(original, root / "link")
            except OSError as error:
                self.skipTest(f"hardlinks unavailable: {error}")
            if not original.stat().st_ino:
                self.skipTest("filesystem does not expose a file identity")
            self.assertEqual(allocated_bytes(root), before)

    def test_allocation_preserves_zero_sparse_blocks(self):
        allocated_bytes = runpy.run_path(str(SCRIPT))["allocated_bytes"]
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            sparse = root / "sparse"
            with sparse.open("wb") as stream:
                stream.truncate(1024 * 1024)
            info = sparse.stat()
            if not hasattr(info, "st_blocks"):
                self.skipTest("filesystem does not expose allocated blocks")
            self.assertEqual(allocated_bytes(root), info.st_blocks * 512)

    def make_fixture(self, directory: Path) -> Path:
        fixture = directory / "fixture"
        (fixture / "src").mkdir(parents=True)
        (fixture / "Cargo.toml").write_text(
            """[package]
name = "scoped-cargo-fixture"
version = "0.1.0"
edition = "2021"
build = "build.rs"
""",
            encoding="utf-8",
        )
        (fixture / "src" / "lib.rs").write_text("pub fn fixture() -> u8 { 1 }\n", encoding="utf-8")
        (fixture / "build.rs").write_text(
            """use std::{env, thread, time::Duration};

#[cfg(unix)]
static GOT_INT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[cfg(unix)]
extern "C" fn on_int(_: i32) {
    GOT_INT.store(true, std::sync::atomic::Ordering::SeqCst);
}

fn main() {
    #[cfg(unix)]
    if env::var_os("KDV_FIXTURE_IGNORE_TERM").is_some() {
        unsafe extern "C" { fn signal(signal: i32, handler: usize) -> usize; }
        unsafe { signal(15, 1); }
    }
    #[cfg(unix)]
    if env::var_os("KDV_FIXTURE_IGNORE_INT").is_some() {
        unsafe extern "C" { fn signal(signal: i32, handler: usize) -> usize; }
        unsafe { signal(2, on_int as *const () as usize); }
    }
    #[cfg(unix)]
    if env::var_os("KDV_FIXTURE_IGNORE_HUP").is_some() {
        unsafe extern "C" { fn signal(signal: i32, handler: usize) -> usize; }
        unsafe { signal(1, on_int as *const () as usize); }
    }
    if let Ok(marker) = env::var("KDV_FIXTURE_MARKER") {
        std::fs::write(marker, std::process::id().to_string()).unwrap();
    }
    if let Ok(release) = env::var("KDV_FIXTURE_RELEASE") {
        while !std::path::Path::new(&release).exists() {
            #[cfg(unix)]
            if GOT_INT.load(std::sync::atomic::Ordering::SeqCst) {
                if let Ok(marker) = env::var("KDV_FIXTURE_SIGNAL_MARKER") {
                    std::fs::write(marker, "received").unwrap();
                }
            }
            thread::sleep(Duration::from_millis(20));
        }
    }
    let seconds = env::var("KDV_FIXTURE_SLEEP").unwrap_or_default().parse().unwrap_or(0.0);
    thread::sleep(Duration::from_secs_f64(seconds));
}
""",
            encoding="utf-8",
        )
        return fixture

    def invoke(self, root: Path, receipt: Path, fixture: Path, extra=None, env=None):
        command = [sys.executable, str(SCRIPT), "--root", str(root), "--receipt", str(receipt), "--"]
        command.extend(extra or ["build", "--offline", "--manifest-path", str(fixture / "Cargo.toml")])
        child_env = os.environ.copy()
        child_env.update(env or {})
        return self.run_scoped(command, root, child_env)

    def run_scoped(self, command, root: Path, env=None, timeout=90):
        process = subprocess.Popen(command, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        try:
            stdout, stderr = process.communicate(timeout=timeout)
        except subprocess.TimeoutExpired:
            process.terminate()
            try:
                stdout, stderr = process.communicate(timeout=5)
            except subprocess.TimeoutExpired:
                if os.name == "posix":
                    for marker in root.glob("kdv-cargo-*/.kdv-scoped-cargo.json"):
                        try:
                            data = json.loads(marker.read_text(encoding="utf-8"))
                            group = data.get("process_group")
                            if data.get("owner_pid") == process.pid and isinstance(group, int) and group > 0:
                                os.killpg(group, signal.SIGKILL)
                        except (OSError, ValueError):
                            continue
                process.kill()
                stdout, stderr = process.communicate(timeout=5)
            self.fail(f"scoped Cargo timed out: stdout={stdout!r} stderr={stderr!r}")
        return subprocess.CompletedProcess(command, process.returncode, stdout, stderr)

    @staticmethod
    def child_directories(root: Path):
        return [path for path in root.iterdir() if path.is_dir()]

    def wait_for_children(self, root: Path, minimum: int, process=None):
        deadline = time.monotonic() + 10
        while time.monotonic() < deadline:
            children = self.child_directories(root)
            if len(children) >= minimum:
                return children
            if process is not None and process.poll() is not None:
                break
            time.sleep(0.02)
        self.fail(f"scoped output directories did not reach {minimum}: {self.child_directories(root)}")

    def test_three_sequential_builds_leave_no_accumulated_output(self):
        with tempfile.TemporaryDirectory() as directory:
            workspace = Path(directory)
            root = workspace / "scoped"
            root.mkdir()
            unrelated = root / "keep-me.txt"
            unrelated.write_text("unrelated\n", encoding="utf-8")
            fixture = self.make_fixture(workspace)

            for index in range(3):
                receipt = workspace / f"receipt-{index}.json"
                result = self.invoke(root, receipt, fixture)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(self.child_directories(root), [])
                data = json.loads(receipt.read_text(encoding="utf-8"))
                self.assertIn("peak_bytes", data)
                self.assertIn("retained_bytes", data)
                self.assertGreaterEqual(data["peak_bytes"], data["retained_bytes"])
            self.assertEqual(unrelated.read_text(encoding="utf-8"), "unrelated\n")

    def test_parallel_builds_do_not_remove_another_active_output(self):
        with tempfile.TemporaryDirectory() as directory:
            workspace = Path(directory)
            root = workspace / "scoped"
            root.mkdir()
            fixture = self.make_fixture(workspace)
            first_receipt = workspace / "first.json"
            second_receipt = workspace / "second.json"
            release = workspace / "release-first"
            first_args = [sys.executable, str(SCRIPT), "--root", str(root), "--receipt", str(first_receipt), "--", "build", "--offline", "--manifest-path", str(fixture / "Cargo.toml")]
            second_args = [sys.executable, str(SCRIPT), "--root", str(root), "--receipt", str(second_receipt), "--", "build", "--offline", "--manifest-path", str(fixture / "Cargo.toml")]
            first = subprocess.Popen(first_args, env={**os.environ, "KDV_FIXTURE_RELEASE": str(release)}, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, text=True)
            second = None
            try:
                self.wait_for_children(root, 1, first)
                second = subprocess.Popen(second_args, env=os.environ.copy(), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, text=True)
                self.wait_for_children(root, 2, second)
                self.assertEqual(second.wait(timeout=90), 0)
                self.assertIsNone(first.poll(), "the slower build must still own its output")
                self.assertGreaterEqual(len(self.child_directories(root)), 1)
                release.touch()
                self.assertEqual(first.wait(timeout=90), 0)
            finally:
                release.touch()
                if first.poll() is None:
                    first.kill()
                    first.wait(timeout=5)
                if second is not None and second.poll() is None:
                    second.kill()
                    second.wait(timeout=5)
            self.assertEqual(self.child_directories(root), [])

    def test_failed_build_is_cleaned_without_touching_unrelated_file(self):
        with tempfile.TemporaryDirectory() as directory:
            workspace = Path(directory)
            root = workspace / "scoped"
            root.mkdir()
            unrelated = root / "keep-me.txt"
            unrelated.write_text("must remain\n", encoding="utf-8")
            fixture = self.make_fixture(workspace)
            (fixture / "src" / "lib.rs").write_text("this is not valid rust\n", encoding="utf-8")
            receipt = workspace / "failed.json"
            result = self.invoke(root, receipt, fixture)
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual(self.child_directories(root), [])
            self.assertEqual(unrelated.read_text(encoding="utf-8"), "must remain\n")
            self.assertTrue(receipt.exists())
            self.assertIn("peak_bytes", json.loads(receipt.read_text(encoding="utf-8")))

    def test_output_limit_stops_build_and_records_cleanup(self):
        with tempfile.TemporaryDirectory() as directory:
            workspace = Path(directory)
            root = workspace / "scoped"
            root.mkdir()
            fixture = self.make_fixture(workspace)
            receipt = workspace / "limited.json"
            command = [sys.executable, str(SCRIPT), "--root", str(root), "--receipt", str(receipt), "--limit-bytes", "1", "--", "build", "--offline", "--manifest-path", str(fixture / "Cargo.toml")]
            result = self.run_scoped(command, root)
            self.assertNotEqual(result.returncode, 0)
            data = json.loads(receipt.read_text(encoding="utf-8"))
            self.assertTrue(data["limit_exceeded"])
            self.assertGreater(data["peak_bytes"], 1)
            self.assertEqual(data["retained_bytes"], 0)
            self.assertEqual(self.child_directories(root), [])

    def test_rejects_attempts_to_override_wrapper_output_directory(self):
        with tempfile.TemporaryDirectory() as directory:
            workspace = Path(directory)
            root = workspace / "scoped"
            root.mkdir()
            fixture = self.make_fixture(workspace)
            for option in (["--target-dir", str(workspace / "escape")], ["--config", str(workspace / "config.toml")], ["-C", str(workspace)]):
                with self.subTest(option=option):
                    result = self.invoke(root, workspace / "rejected.json", fixture, ["build", "--offline", *option, "--manifest-path", str(fixture / "Cargo.toml")])
                    self.assertNotEqual(result.returncode, 0)
                    self.assertEqual(self.child_directories(root), [])
            self.assertFalse((workspace / "escape").exists())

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

    def assert_signal_keeps_output_until_child_exits(self, signum, fixture_flag):
        with tempfile.TemporaryDirectory() as directory:
            workspace = Path(directory)
            root = workspace / "scoped"
            root.mkdir()
            fixture = self.make_fixture(workspace)
            receipt = workspace / "interrupted.json"
            marker = workspace / "cargo-child-alive"
            signal_marker = workspace / "child-received-sigint"
            release = workspace / "release-child"
            args = [sys.executable, str(SCRIPT), "--root", str(root), "--receipt", str(receipt), "--", "build", "--offline", "--manifest-path", str(fixture / "Cargo.toml")]
            process = subprocess.Popen(args, env={**os.environ, "KDV_FIXTURE_RELEASE": str(release), "KDV_FIXTURE_MARKER": str(marker), fixture_flag: "1", "KDV_FIXTURE_SIGNAL_MARKER": str(signal_marker)}, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, text=True)
            group = None
            try:
                owned = self.wait_for_children(root, 1, process)[0]
                deadline = time.monotonic() + 30
                while not marker.exists() and process.poll() is None and time.monotonic() < deadline:
                    time.sleep(0.02)
                self.assertTrue(marker.exists(), f"the real cargo child did not reach the hold point; wrapper exit={process.poll()}")
                group = json.loads((owned / ".kdv-scoped-cargo.json").read_text(encoding="utf-8"))["process_group"]
                process.send_signal(signum)
                deadline = time.monotonic() + 10
                while not signal_marker.exists() and process.poll() is None and time.monotonic() < deadline:
                    time.sleep(0.02)
                self.assertTrue(signal_marker.exists(), "the live child must observe the forwarded signal")
                self.assertIsNone(process.poll(), "wrapper must wait for its child before cleanup")
                self.assertEqual(len(self.child_directories(root)), 1)
                release.touch()
                self.assertEqual(process.wait(timeout=15), 128 + signum)
                self.assertEqual(self.child_directories(root), [])
                self.assertEqual(json.loads(receipt.read_text(encoding="utf-8"))["retained_bytes"], 0)
            finally:
                release.touch()
                if process.poll() is None:
                    try:
                        process.wait(timeout=15)
                    except subprocess.TimeoutExpired:
                        for owned in root.glob("kdv-cargo-*/.kdv-scoped-cargo.json"):
                            try:
                                group = json.loads(owned.read_text(encoding="utf-8"))["process_group"]
                                if isinstance(group, int) and group > 0:
                                    os.killpg(group, signal.SIGKILL)
                            except (OSError, ValueError, KeyError):
                                continue
                        process.kill()
                        process.wait(timeout=5)
                if isinstance(group, int) and group > 0:
                    alive = runpy.run_path(str(SCRIPT))["group_is_alive"]
                    deadline = time.monotonic() + 15
                    while alive(group) and time.monotonic() < deadline:
                        time.sleep(0.02)
                    if alive(group):
                        os.killpg(group, signal.SIGKILL)
                        deadline = time.monotonic() + 5
                        while alive(group) and time.monotonic() < deadline:
                            time.sleep(0.02)
                    self.assertFalse(alive(group), "fixture process group must exit before temporary cleanup")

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
                exited = runpy.run_path(str(SCRIPT.parent / "scoped_cargo_windows.py"))["owner_pid_exited"]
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
                exited = runpy.run_path(str(SCRIPT.parent / "scoped_cargo_windows.py"))["owner_pid_exited"]
                deadline = time.monotonic() + 10
                while not exited(child_pid) and time.monotonic() < deadline:
                    time.sleep(0.05)
                self.assertTrue(exited(child_pid), "timed-out wrapper must terminate its build child")
            finally:
                release.touch()


if __name__ == "__main__":
    unittest.main()
