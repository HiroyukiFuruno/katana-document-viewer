from __future__ import annotations

import subprocess
import sys
import tempfile
from pathlib import Path
import unittest

import verification_state_execution as execution
import verification_state_focus_execution as focus

MODULE_PATH = Path(__file__).with_name("verification_state.py")


class VerificationFixture(unittest.TestCase):
    def setUp(self) -> None:
        self.temporary = tempfile.TemporaryDirectory()
        self.repo = Path(self.temporary.name)
        subprocess.run(["git", "init", "-q"], cwd=self.repo, check=True)
        (self.repo / "Cargo.toml").write_text("[workspace]\n", encoding="utf-8")
        source = self.repo / "crates/kdv/src/lib.rs"
        source.parent.mkdir(parents=True)
        source.write_text("fn main() {}\n", encoding="utf-8")
        (source.parent / "other.rs").write_text("fn other() {}\n", encoding="utf-8")
        subprocess.run(["git", "add", "Cargo.toml", "crates/kdv/src/lib.rs", "crates/kdv/src/other.rs"], cwd=self.repo, check=True)
        subprocess.run(["git", "-c", "user.email=test@example.invalid", "-c", "user.name=test", "commit", "-qm", "init"], cwd=self.repo, check=True)
        self.receipt = self.repo / "tmp" / "verification.json"

    def succeed(self, _command: tuple[str, ...], _repo: Path) -> int:
        return 0

    def execute_failure(self, _command: tuple[str, ...], _repo: Path) -> int:
        return 7

    def pass_preflight(self) -> None:
        self.assertEqual(execution.run_stage(self.repo, self.receipt, "coverage-preflight", self.succeed), 0)

    def pass_focus(self, source: str = "crates/kdv/src/lib.rs") -> None:
        arguments = ["--package", "katana-document-viewer", "--lib", "--test-filter", "one_test", "--source", source]
        self.assertEqual(focus.run_focus(self.repo, self.receipt, arguments, self.succeed), 0)

    def tearDown(self) -> None:
        self.temporary.cleanup()

    def start_external_receipt_locker(self) -> subprocess.Popen[str]:
        program = """
from pathlib import Path
import sys
import time

sys.path.insert(0, str(Path(sys.argv[1]).parent))
from verification_state_identity import receipt_lock

with receipt_lock(Path(sys.argv[2])):
    print("locked", flush=True)
    time.sleep(60)
"""
        process = subprocess.Popen(
            [sys.executable, "-c", program, str(MODULE_PATH), str(self.receipt)],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )
        assert process.stdout is not None
        self.assertEqual(process.stdout.readline().strip(), "locked")
        return process
