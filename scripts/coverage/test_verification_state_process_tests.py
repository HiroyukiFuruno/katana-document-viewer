from __future__ import annotations

import os
import subprocess
import sys
from pathlib import Path
import unittest
from unittest.mock import patch

import verification_state_common as common
import verification_state_admission as admission
import verification_state_execution as execution
import verification_state_identity as receipts
import verification_state_process_lifecycle as processes


class ProcessCases:
    def test_process_liveness_check_does_not_terminate_a_live_process(self) -> None:
        process = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(30)"])
        try:
            self.assertTrue(processes.process_is_alive(process.pid))
            self.assertIsNone(process.poll())
        finally:
            process.terminate()
            process.wait()
        self.assertFalse(processes.process_is_alive(process.pid))

    @unittest.skipUnless(os.name == "posix", "process-group liveness requires POSIX signals")
    def test_process_group_liveness_uses_ps_when_signal_zero_is_not_permitted(self) -> None:
        group = 7318
        with patch.object(sys, "platform", "darwin"), patch.object(
            os, "killpg", side_effect=PermissionError
        ), patch.object(
            subprocess,
            "run",
            return_value=subprocess.CompletedProcess([], 0, f"{group} S\n", ""),
        ):
            self.assertTrue(processes.process_group_is_alive(group))

        with patch.object(sys, "platform", "darwin"), patch.object(
            os, "killpg", side_effect=PermissionError
        ), patch.object(
            subprocess,
            "run",
            return_value=subprocess.CompletedProcess([], 0, f"{group} Z\n", ""),
        ):
            self.assertFalse(processes.process_group_is_alive(group))

    def test_running_stage_is_rejected_after_abnormal_stop(self) -> None:
        receipt = receipts.new_receipt(self.repo, self.receipt)
        receipt["stages"] = {"check": {"state": "running", "command": list(common.STAGE_COMMANDS["check"])}}
        receipts.write_receipt(self.receipt, receipt)
        self.assertEqual(admission.admission_errors(self.repo, self.receipt, ["check"]), ["required stage did not pass: check"])

    def test_coverage_start_admission_rejects_stale_running_coverage(self) -> None:
        self.pass_preflight()
        receipt = receipts.load_receipt(self.repo, self.receipt)
        stages = receipt["stages"]
        assert isinstance(stages, dict)
        stages["coverage"] = {"state": "running", "command": list(common.STAGE_COMMANDS["coverage"])}
        receipts.write_receipt(self.receipt, receipt)
        self.assertEqual(
            admission.coverage_start_errors(self.repo, self.receipt),
            ["coverage is already running or was interrupted"],
        )

    def test_live_prior_coverage_is_not_overwritten_by_wrapper_retry(self) -> None:
        self.pass_preflight()
        receipt = receipts.load_receipt(self.repo, self.receipt)
        stages = receipt["stages"]
        assert isinstance(stages, dict)
        stages["coverage"] = {
            "state": "running",
            "command": list(common.STAGE_COMMANDS["coverage"]),
            "runner_pid": os.getpid(),
        }
        receipts.write_receipt(self.receipt, receipt)
        with self.assertRaisesRegex(ValueError, "process has not exited"):
            execution.run_stage(self.repo, self.receipt, "coverage", self.succeed)
        recovered = receipts.load_receipt(self.repo, self.receipt)
        recovered_stages = recovered["stages"]
        assert isinstance(recovered_stages, dict)
        self.assertEqual(recovered_stages["coverage"]["state"], "running")
        self.assertEqual(recovered["coverage_failures"], [])

    def test_stale_running_coverage_becomes_fail_closed_history_before_source_reset(self) -> None:
        self.pass_preflight()
        receipt = receipts.load_receipt(self.repo, self.receipt)
        stages = receipt["stages"]
        assert isinstance(stages, dict)
        stages["coverage"] = {
            "state": "running",
            "command": list(common.STAGE_COMMANDS["coverage"]),
            "runner_pid": 999_999_999,
        }
        receipts.write_receipt(self.receipt, receipt)
        with self.assertRaisesRegex(ValueError, "without extractable targets"):
            execution.run_stage(self.repo, self.receipt, "coverage", self.succeed)
        recorded = receipts.load_receipt(self.repo, self.receipt)
        failures = recorded["coverage_failures"]
        assert isinstance(failures, list)
        self.assertEqual(len(failures), 1)
        self.assertEqual(failures[0]["reason"], "coverage was interrupted before its process exit was collected")

        # A preflight on changed sources replaces the stage receipt, but must
        # preserve the recorded interruption so it cannot reopen coverage.
        (self.repo / "crates/kdv/src/lib.rs").write_text("fn main() { println!(\"changed\"); }\n", encoding="utf-8")
        self.pass_preflight()
        preserved = receipts.load_receipt(self.repo, self.receipt)
        preserved_failures = preserved["coverage_failures"]
        assert isinstance(preserved_failures, list)
        self.assertEqual(len(preserved_failures), 1)
        with self.assertRaisesRegex(ValueError, "without extractable targets"):
            execution.run_stage(self.repo, self.receipt, "coverage", self.succeed)

    def test_advisory_lock_blocks_concurrent_retry_then_stale_coverage_is_reconciled(self) -> None:
        self.pass_preflight()
        receipt = receipts.load_receipt(self.repo, self.receipt)
        stages = receipt["stages"]
        assert isinstance(stages, dict)
        stages["coverage"] = {
            "state": "running",
            "command": list(common.STAGE_COMMANDS["coverage"]),
            "runner_pid": 999_999_999,
        }
        receipts.write_receipt(self.receipt, receipt)
        process = self.start_external_receipt_locker()
        try:
            with self.assertRaisesRegex(ValueError, "already in use"):
                execution.run_stage(self.repo, self.receipt, "coverage", self.succeed)
            process.terminate()
            process.wait(timeout=10)
            # The operating system releases the advisory lock after the owner
            # dies, but the old coverage state is still converted to a
            # fail-closed failure before another coverage command can begin.
            with self.assertRaisesRegex(ValueError, "without extractable targets"):
                execution.run_stage(self.repo, self.receipt, "coverage", self.succeed)
            recovered = receipts.load_receipt(self.repo, self.receipt)
            failures = recovered["coverage_failures"]
            assert isinstance(failures, list)
            self.assertEqual(len(failures), 1)
        finally:
            if process.poll() is None:
                process.kill()
                process.wait(timeout=10)
            if process.stdout is not None:
                process.stdout.close()
            if process.stderr is not None:
                process.stderr.close()

    def test_aborted_coverage_is_recorded_and_preserved_after_source_edit(self) -> None:
        self.pass_preflight()

        def abort(_command: tuple[str, ...], _repo: Path) -> int:
            raise KeyboardInterrupt

        with self.assertRaises(KeyboardInterrupt):
            execution.run_stage(self.repo, self.receipt, "coverage", abort)
        aborted = receipts.load_receipt(self.repo, self.receipt)
        aborted_stages = aborted["stages"]
        assert isinstance(aborted_stages, dict)
        self.assertEqual(aborted_stages["coverage"]["state"], "aborted")
        aborted_failures = aborted["coverage_failures"]
        assert isinstance(aborted_failures, list)
        self.assertEqual(len(aborted_failures), 1)

        (self.repo / "crates/kdv/src/lib.rs").write_text("fn main() { println!(\"fixed\"); }\n", encoding="utf-8")
        self.pass_preflight()
        preserved = receipts.load_receipt(self.repo, self.receipt)
        preserved_failures = preserved["coverage_failures"]
        assert isinstance(preserved_failures, list)
        self.assertEqual(len(preserved_failures), 1)
        with self.assertRaisesRegex(ValueError, "without extractable targets"):
            execution.run_stage(self.repo, self.receipt, "coverage", self.succeed)
