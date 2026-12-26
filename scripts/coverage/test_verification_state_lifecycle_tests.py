from __future__ import annotations
import socket
import subprocess
import sys
import threading
from test_verification_state_support import MODULE_PATH

from pathlib import Path

import verification_state_admission as admission
import verification_state_execution as execution
import verification_state_identity as receipts


class LifecycleCases:
    def test_missing_receipt_is_rejected(self) -> None:
        self.assertEqual(admission.admission_errors(self.repo, self.receipt, ["check"]), ["verification receipt is missing"])

    def test_passed_stage_admits_same_source(self) -> None:
        result = execution.run_stage(self.repo, self.receipt, "check", self.succeed)
        self.assertEqual(result, 0)
        self.assertEqual(admission.admission_errors(self.repo, self.receipt, ["check"]), [])

    def test_failed_stage_is_rejected(self) -> None:
        execution.run_stage(self.repo, self.receipt, "check", self.execute_failure)
        self.assertEqual(admission.admission_errors(self.repo, self.receipt, ["check"]), ["required stage did not pass: check"])

    def test_source_edit_invalidates_passed_stage(self) -> None:
        execution.run_stage(self.repo, self.receipt, "check", self.succeed)
        (self.repo / "crates/kdv/src/lib.rs").write_text("fn main() { println!(\"changed\"); }\n", encoding="utf-8")
        self.assertEqual(
            admission.admission_errors(self.repo, self.receipt, ["check"]),
            ["verification receipt input digest does not match current source"],
        )

    def test_dependent_stage_requires_prior_stage(self) -> None:
        receipts.write_receipt(self.receipt, receipts.new_receipt(self.repo, self.receipt))
        with self.assertRaisesRegex(ValueError, "required stage is missing"):
            execution.run_stage(self.repo, self.receipt, "coverage", self.succeed)

    def test_release_admission_requires_check_and_coverage(self) -> None:
        self.pass_preflight()
        execution.run_stage(self.repo, self.receipt, "check", self.succeed)
        self.assertEqual(admission.admission_errors(self.repo, self.receipt, ["check", "coverage"]), [
            "required stage is missing: coverage"
        ])
        execution.run_stage(self.repo, self.receipt, "coverage", self.succeed)
        self.assertEqual(admission.admission_errors(self.repo, self.receipt, ["check", "coverage"]), [])

    def test_successful_coverage_can_run_again_for_clean_release(self) -> None:
        self.pass_preflight()
        self.assertEqual(execution.run_stage(self.repo, self.receipt, "coverage", self.succeed), 0)
        self.assertEqual(execution.run_stage(self.repo, self.receipt, "coverage", self.succeed), 0)

    def test_forged_command_is_rejected(self) -> None:
        self.pass_preflight()
        receipt = receipts.load_receipt(self.repo, self.receipt)
        stages = receipt["stages"]
        assert isinstance(stages, dict)
        stages["coverage-preflight"]["command"] = ["true"]
        receipts.write_receipt(self.receipt, receipt)
        self.assertEqual(
            admission.admission_errors(self.repo, self.receipt, ["coverage-preflight"]),
            ["required stage command does not match registry: coverage-preflight"],
        )

    def test_edit_during_stage_fails_even_if_command_succeeds(self) -> None:
        def edit_source(_command: tuple[str, ...], _repo: Path) -> int:
            (self.repo / "crates/kdv/src/lib.rs").write_text("fn main() { println!(\"edited\"); }\n", encoding="utf-8")
            return 0

        self.assertEqual(execution.run_stage(self.repo, self.receipt, "coverage-preflight", edit_source), 3)
        self.assertEqual(admission.admission_errors(self.repo, self.receipt, ["coverage-preflight"]), [
            "verification receipt input digest does not match current source"
        ])

    def test_just_fixture_allows_internal_admission_and_rejects_external_admission(self) -> None:
        command = [
            sys.executable, str(MODULE_PATH), "--repo", str(self.repo),
            "--receipt", str(self.receipt), "admit", "--coverage-start",
        ]
        with socket.socket() as server:
            server.bind(("127.0.0.1", 0))
            server.listen(1)
            server.settimeout(10)
            self._write_admission_fixture(server.getsockname(), command)
            self.assertEqual(execution.run_stage(self.repo, self.receipt, "coverage-preflight"), 0)
            results = []
            runner = threading.Thread(
                target=lambda: results.append(execution.run_stage(self.repo, self.receipt, "coverage"))
            )
            runner.start()
            try:
                # 検査プロセスが開始した後、外部からの検査が終わるまで同じ実行を維持する。
                connection, _ = server.accept()
                with connection:
                    external = subprocess.run(command, cwd=self.repo, capture_output=True, text=True)
                    connection.sendall(b"1")
            finally:
                runner.join(timeout=10)
        self.assertFalse(runner.is_alive())
        self.assertEqual(external.returncode, 2)
        self.assertIn("already running", external.stderr)
        self.assertEqual(results, [0])
        self.assertTrue((self.repo / "tmp/token").read_text())

    def _write_admission_fixture(self, address, command):
        (self.repo / "Justfile").write_text(
            'set shell := ["python3", "-c"]\n'
            'coverage-preflight:\n    pass\n'
            '_check:\n    pass\n'
            '_coverage:\n'
            '    import os, socket, subprocess; from pathlib import Path; '
            'Path("tmp/token").write_text(os.environ.get("KDV_COVERAGE_ADMISSION_TOKEN", "")); '
            f'channel = socket.create_connection({address!r}, timeout=10); '
            'assert channel.recv(1) == b"1"; channel.close(); '
            f'subprocess.run({command!r}, check=True)\n',
            encoding="utf-8",
        )
