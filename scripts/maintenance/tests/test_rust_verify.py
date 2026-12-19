"""Local verification must retain active outputs and release unused ones."""

import json
import os
from pathlib import Path
import runpy
import shutil
import signal
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parents[1]
SCRIPT = HERE / "rust-verify.py"
with patch.object(sys, "path", [str(HERE), *sys.path]):
    owner = runpy.run_path(str(SCRIPT))

WRITE = """
import os
from pathlib import Path
target = Path(os.environ['CARGO_TARGET_DIR'])
assert str(target) == os.environ['CARGO_BUILD_BUILD_DIR']
target.mkdir(exist_ok=True)
output = target / 'binary'
output.write_text('artifact')
"""


@unittest.skipUnless(os.name == "posix" and shutil.which("lsof"), "local POSIX verification")
class RustVerifyTest(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name).resolve()
        self.receipt = self.root / "proof.json"
        env = {k: v for k, v in os.environ.items() if k not in owner["EXTERNAL"]}
        env["WORKSPACE_RUST_CACHE"] = "0"
        self.enterContext(patch.dict(os.environ, env, clear=True))

    def report(self):
        return json.loads(self.receipt.read_text())

    def run_code(self, code):
        return owner["verify"]([sys.executable, "-c", code], self.root, self.receipt)

    def test_success_and_failure_reclaim_only_owned_target_after_last_use(self):
        other = self.root / "kdv-rust-verify-other"
        other.mkdir()
        for status in (0, 7):
            self.receipt = self.root / f"{status}.json"
            code = WRITE + """
import subprocess, sys
subprocess.run([sys.executable, '-c',
                'import sys,pathlib; assert pathlib.Path(sys.argv[1]).read_text() == "artifact"',
                str(output)], check=True)
"""
            self.assertEqual(self.run_code(code + f"raise SystemExit({status})"), status)
            report = self.report()
            self.assertTrue(report["reclaimed"])
            self.assertFalse(Path(report["target"]).parent.exists())
            self.assertGreater(report["before_cleanup_bytes"], 0)
            self.assertTrue(other.exists())

    def test_explicit_reuse_and_outer_ownership_never_nest(self):
        for name in sorted(owner["EXTERNAL"]):
            with self.subTest(name=name), patch.dict(os.environ, {name: str(self.root)}):
                self.assertEqual(self.run_code(f"import os; assert os.environ[{name!r}] == {str(self.root)!r}"), 0)
                self.assertFalse(self.receipt.exists())

    def test_unknown_usage_and_replaced_directory_fail_closed(self):
        def unavailable(_path):
            raise ValueError("unverified")
        with patch.dict(owner["verify"].__globals__, {"open_output": unavailable}):
            self.assertEqual(self.run_code(WRITE), 1)
            self.assertTrue((Path(self.report()["target"]) / "binary").is_file())
        self.receipt = self.root / "replaced.json"
        change = """
parent = target.parent
parent.rename(parent.with_suffix('.moved'))
parent.mkdir()
(parent / 'keep').touch()
"""
        self.assertEqual(self.run_code(WRITE + change), 1)
        self.assertTrue((Path(self.report()["target"]).parent / "keep").exists())

    def test_lsof_record_separator_preserves_path_boundaries(self):
        target = self.root / "target"
        path = os.fsencode(target)
        for prefix in (b"p10\0\n", b"p10\0\nf4\0"):
            for suffix, active in ((b"", True), (b"/a\nb", True), (b"-old/file", False)):
                data = prefix + b"n" + path + suffix + b"\0\n"
                with self.subTest(prefix=prefix, suffix=suffix), patch.object(
                    subprocess, "run", return_value=subprocess.CompletedProcess([], 0, data)
                ):
                    self.assertEqual(owner["open_output"](target), active)

    def test_orphan_in_separate_session_is_observed_after_descriptor_close(self):
        proof = self.root / "child"
        inner = """
import pathlib,sys,time
with open(sys.argv[1]) as artifact:
    proof = pathlib.Path(sys.argv[2])
    proof.touch()
    deadline = time.monotonic() + 30
    while not proof.with_suffix('.observed').exists():
        if time.monotonic() >= deadline:
            raise TimeoutError('owner did not observe the open artifact')
        time.sleep(0.02)
    assert pathlib.Path(sys.argv[1]).exists()
    proof.write_text(artifact.read())
"""
        launch = f"""
import sys,subprocess,time
proof = Path({str(proof)!r})
subprocess.Popen([sys.executable, '-c', {inner!r}, str(output), str(proof)],
                 close_fds=True, start_new_session=True)
deadline = time.monotonic() + 10
while not proof.exists():
    if time.monotonic() >= deadline:
        raise TimeoutError('child did not open the artifact')
    time.sleep(0.01)
"""
        open_output = owner["open_output"]

        def observe(path):
            active = open_output(path)
            if active:
                proof.with_suffix(".observed").touch()
            return active

        with patch.dict(owner["verify"].__globals__, {"open_output": observe}):
            self.assertEqual(self.run_code(WRITE + launch), 0)
        self.assertEqual(proof.read_text(), "artifact")
        self.assertTrue(self.report()["reclaimed"])

    def test_parallel_reaping_cannot_claim_a_running_verification(self):
        code = WRITE + f"""
import runpy
scoped = runpy.run_path({str(HERE / 'scoped-cargo.py')!r})
assert scoped['acquire_lease'](target.parent / scoped['LEASE'], False) is None
scoped['reap_posix'](target.parent.parent)
assert output.read_text() == 'artifact'
"""
        self.assertEqual(self.run_code(code), 0)
        self.assertTrue(self.report()["reclaimed"])
        self.assertFalse(Path(self.report()["target"]).parent.exists())

    def test_forward_signals_and_wait_for_last_writer(self):
        for sig in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
            with self.subTest(sig=sig):
                self.receipt = self.root / f"signal-{int(sig)}.json"
                proof = self.root / f"observed-{int(sig)}"
                code = WRITE + f"""
import signal, time
def handle(sig, frame):
    time.sleep(0.05)
    Path({str(proof)!r}).write_text(output.read_text())
    raise SystemExit(3)
signal.signal({int(sig)}, handle)
os.kill(os.getppid(), {int(sig)})
signal.pause()
"""
                self.assertEqual(self.run_code(code), 128 + sig)
                self.assertEqual(proof.read_text(), "artifact")
                self.assertTrue(self.report()["reclaimed"])


if __name__ == "__main__":
    unittest.main()
