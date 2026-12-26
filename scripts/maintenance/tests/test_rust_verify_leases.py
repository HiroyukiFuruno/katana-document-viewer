"""実ファイルを開く前の利用者と、ロックの置換を検査する。"""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

if __package__:
    from .test_rust_verify import HERE, WRITE, owner
else:
    from test_rust_verify import HERE, WRITE, owner


@unittest.skipUnless(os.name == "posix" and shutil.which("lsof"), "POSIX output lease")
class VerificationLeaseTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name).resolve()
        self.receipt = self.root / "receipt.json"
        environment = {k: v for k, v in os.environ.items() if k not in owner["EXTERNAL"]}
        environment.update(WORKSPACE_RUST_CACHE="0", CARGO_HOME=str(self.root / "cargo"))
        self.enterContext(patch.dict(os.environ, environment, clear=True))

    def verify(self, script):
        status = owner["verify"]([sys.executable, "-c", WRITE + script], self.root, self.receipt)
        return status, json.loads(self.receipt.read_text())

    def test_nested_cleanup_protection_lasts_for_the_whole_owner_scope(self):
        key = "CARGO_CAPACITY_PROTECTED_REFS"
        existing = json.dumps([str(self.root / "existing")])
        with patch.dict(os.environ, {key: existing}):
            status, receipt = self.verify(f"""
import json, subprocess, sys
assert json.loads(os.environ[{key!r}]) == json.loads({existing!r}) + [str(target)]
child = 'import os,json,sys; assert sys.argv[1] in json.loads(os.environ["{key}"])'
subprocess.run([sys.executable, '-c', child, str(target)], check=True)
""")
            self.assertEqual(os.environ[key], existing)
        self.assertEqual(status, 0, receipt)
        self.assertFalse(Path(receipt["target"]).exists())

    def test_malformed_protection_setting_does_not_create_an_unowned_directory(self):
        with patch.dict(os.environ, {"CARGO_CAPACITY_PROTECTED_REFS": '["relative"]'}):
            status, receipt = self.verify("")
        self.assertEqual(status, 1)
        self.assertIn("absolute paths", receipt["error"])
        self.assertEqual(list(self.root.glob("kdv-rust-verify-*")), [])

    def test_new_session_keeps_lease_until_first_read_after_parent_exit(self):
        ready = self.root / "ready"
        observed = self.root / "observed"
        proof = self.root / "proof"
        detached = f"""
import os, sys, time
from pathlib import Path
sys.path.insert(0, {str(HERE)!r})
from guard_build_cache_session import borrowing_output

with borrowing_output():
    Path({str(ready)!r}).touch()
    deadline = time.monotonic() + 15
    while not Path({str(observed)!r}).exists():
        if time.monotonic() > deadline:
            raise TimeoutError("owner did not observe the borrower")
        time.sleep(0.01)
    target = Path(os.environ["CARGO_TARGET_DIR"])
    Path({str(proof)!r}).write_text((target / "binary").read_text())
"""
        launch = f"""
import subprocess, sys, time
subprocess.Popen([sys.executable, "-c", {detached!r}], close_fds=True, start_new_session=True)
deadline = time.monotonic() + 10
while not Path({str(ready)!r}).exists():
    if time.monotonic() > deadline:
        raise TimeoutError("no borrower")
    time.sleep(0.01)
"""
        lifecycle = owner["SCOPED"]["drain_posix_group"].__globals__
        acquire = lifecycle["acquire_lease"]

        def observe(path, blocking):
            result = acquire(path, blocking)
            if result is None:
                observed.touch()
            return result

        with patch.dict(lifecycle, {"acquire_lease": observe}):
            status, receipt = self.verify(launch)
        self.assertEqual(status, 0, receipt)
        self.assertEqual(proof.read_text(), "artifact")
        self.assertTrue(receipt["reclaimed"])
        self.assertFalse(Path(receipt["target"]).exists())

    def test_replacing_a_lease_does_not_transfer_ownership(self):
        status, receipt = self.verify("""
import json
lease = Path(json.loads(os.environ['KDV_RUST_VERIFY_OWNER'])['lease'])
lease.rename(lease.with_suffix('.old'))
lease.touch()
""")
        self.assertEqual(status, 1)
        self.assertIn("lease changed", receipt["error"])
        self.assertFalse(receipt["reclaimed"])
        self.assertEqual((Path(receipt["target"]) / "binary").read_text(), "artifact")

    def abandoned_output(self):
        receipt = self.root / "previous.json"
        producer = WRITE + """
Path(os.environ["KDV_RUST_VERIFY_TRACE"]).write_text('{"stage":"test"}')
"""
        launch = f"""
import sys, runpy
from pathlib import Path
sys.path.insert(0, {str(HERE)!r})
verify = runpy.run_path({str(HERE / 'rust-verify.py')!r})["verify"]
verify.__globals__["wait_unused"] = lambda path: False
sys.exit(verify([sys.executable, "-c", {producer!r}], Path({str(self.root)!r}), Path({str(receipt)!r})))
"""
        previous = subprocess.run([sys.executable, "-c", launch], capture_output=True, text=True)
        self.assertEqual(previous.returncode, 1, previous.stderr)
        report = json.loads(receipt.read_text())
        self.assertIn("still active", report["error"])
        return Path(report["target"])

    def test_last_borrower_protects_output_after_owner_exit_then_next_run_reclaims(self):
        target = self.abandoned_output()
        recover = owner["recover"]
        with patch.dict(os.environ, {"CARGO_CAPACITY_PROTECTED_REFS": json.dumps([str(target)])}):
            self.assertEqual(recover(self.root, owner["open_output"], self.root), [])
        with patch.dict(os.environ, {"CARGO_TARGET_DIR": str(target)}):
            os.environ.pop("KDV_RUST_VERIFY_OWNER", None)
            with owner["borrowing_output"]():
                self.assertEqual(recover(self.root, owner["open_output"], self.root), [])
        with (target / "binary").open() as active:
            self.assertEqual(recover(self.root, owner["open_output"], self.root), [])
            self.assertEqual(active.read(), "artifact")
        status, receipt = self.verify("")
        self.assertEqual(status, 0, receipt)
        self.assertEqual([item["target"] for item in receipt["recovered"]], [str(target)])
        self.assertFalse(target.parent.exists())
        log = self.root / f"{target.parent.name}.recovered.jsonl"
        self.assertEqual(json.loads(log.read_text()), {"stage": "test"})
        self.assertEqual(recover(self.root, owner["open_output"], self.root), [])

    def test_unrelated_evidence_blocks_recovery(self):
        target = self.abandoned_output()
        evidence = target.parent / "keep"
        evidence.write_text("proof")
        self.assertEqual(owner["recover"](self.root, owner["open_output"], self.root), [])
        self.assertEqual(evidence.read_text(), "proof")
        self.assertEqual((target / "binary").read_text(), "artifact")
