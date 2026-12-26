import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time
import unittest

SCRIPT = Path(__file__).resolve().parents[1] / "scoped-cargo.py"

if str(SCRIPT.parent) not in sys.path:
    sys.path.insert(0, str(SCRIPT.parent))

import scoped_cargo_process_lifecycle as lifecycle


class ScopedCargoTestBase(unittest.TestCase):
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
                    alive = lifecycle.group_is_alive
                    deadline = time.monotonic() + 15
                    while alive(group) and time.monotonic() < deadline:
                        time.sleep(0.02)
                    if alive(group):
                        os.killpg(group, signal.SIGKILL)
                        deadline = time.monotonic() + 5
                        while alive(group) and time.monotonic() < deadline:
                            time.sleep(0.02)
                    self.assertFalse(alive(group), "fixture process group must exit before temporary cleanup")
