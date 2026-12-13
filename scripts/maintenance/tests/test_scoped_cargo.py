import json
import os
from pathlib import Path
import runpy
import signal
import subprocess
import sys
import tempfile
import time
import unittest


SCRIPT = Path(__file__).resolve().parents[1] / "scoped-cargo.py"


class ScopedCargoTest(unittest.TestCase):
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

fn main() {
    #[cfg(unix)]
    if env::var_os("KDV_FIXTURE_IGNORE_TERM").is_some() {
        unsafe extern "C" { fn signal(signal: i32, handler: usize) -> usize; }
        unsafe { signal(15, 1); }
    }
    if let Ok(marker) = env::var("KDV_FIXTURE_MARKER") {
        std::fs::write(marker, b"child-alive").unwrap();
    }
    if let Ok(release) = env::var("KDV_FIXTURE_RELEASE") {
        while !std::path::Path::new(&release).exists() {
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
        return subprocess.run(command, env=child_env, capture_output=True, text=True, check=False)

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
            first_args = [sys.executable, str(SCRIPT), "--root", str(root), "--receipt", str(first_receipt), "--", "build", "--offline", "--manifest-path", str(fixture / "Cargo.toml")]
            second_args = [sys.executable, str(SCRIPT), "--root", str(root), "--receipt", str(second_receipt), "--", "build", "--offline", "--manifest-path", str(fixture / "Cargo.toml")]
            first = subprocess.Popen(first_args, env={**os.environ, "KDV_FIXTURE_SLEEP": "3"}, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, text=True)
            second = None
            try:
                self.wait_for_children(root, 1, first)
                second = subprocess.Popen(second_args, env={**os.environ, "KDV_FIXTURE_SLEEP": "0.2"}, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, text=True)
                self.wait_for_children(root, 2, second)
                self.assertEqual(second.wait(timeout=15), 0)
                self.assertIsNone(first.poll(), "the slower build must still own its output")
                self.assertGreaterEqual(len(self.child_directories(root)), 1)
                self.assertEqual(first.wait(timeout=15), 0)
            finally:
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
            result = subprocess.run(command, capture_output=True, text=True, check=False)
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
                deadline = time.monotonic() + 5
                while not marker.exists() and time.monotonic() < deadline:
                    time.sleep(0.02)
                self.assertTrue(marker.exists(), "the real cargo child did not reach the hold point")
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
                while not marker.exists() and time.monotonic() < deadline:
                    time.sleep(0.05)
                self.assertTrue(marker.exists())
                process.kill()
                process.wait(timeout=5)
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


if __name__ == "__main__":
    unittest.main()
