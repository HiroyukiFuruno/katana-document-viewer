import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time

from test_scoped_cargo_support import ScopedCargoTestBase, SCRIPT
import scoped_cargo_resource_accounting as accounting
import scoped_cargo_process_lifecycle as lifecycle
import scoped_cargo_windows as windows


class ScopedCargoCapacityTests(ScopedCargoTestBase):
    def test_allocation_counts_hardlinks_once(self):
        allocated_bytes = accounting.allocated_bytes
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
        allocated_bytes = accounting.allocated_bytes
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            sparse = root / "sparse"
            with sparse.open("wb") as stream:
                stream.truncate(1024 * 1024)
            info = sparse.stat()
            if not hasattr(info, "st_blocks"):
                self.skipTest("filesystem does not expose allocated blocks")
            self.assertEqual(allocated_bytes(root), info.st_blocks * 512)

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
                    exited = windows.owner_pid_exited
                else:
                    alive = lifecycle.process_is_alive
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
