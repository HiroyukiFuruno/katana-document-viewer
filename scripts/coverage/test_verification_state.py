#!/usr/bin/env python3
"""Regression tests for source-bound local verification receipts."""

from __future__ import annotations

import importlib.util
import os
import signal
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path
import unittest
from unittest.mock import patch


MODULE_PATH = Path(__file__).with_name("verification_state.py")
SPEC = importlib.util.spec_from_file_location("verification_state", MODULE_PATH)
assert SPEC and SPEC.loader
STATE = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = STATE
SPEC.loader.exec_module(STATE)


class VerificationStateTests(unittest.TestCase):
    def test_process_liveness_check_does_not_terminate_a_live_process(self) -> None:
        process = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(30)"])
        try:
            self.assertTrue(STATE.process_is_alive(process.pid))
            self.assertIsNone(process.poll())
        finally:
            process.terminate()
            process.wait()
        self.assertFalse(STATE.process_is_alive(process.pid))

    @unittest.skipUnless(os.name == "posix", "process-group liveness requires POSIX signals")
    def test_process_group_liveness_uses_ps_when_signal_zero_is_not_permitted(self) -> None:
        group = 7318
        with patch.object(STATE.sys, "platform", "darwin"), patch.object(
            STATE.os, "killpg", side_effect=PermissionError
        ), patch.object(
            STATE.subprocess,
            "run",
            return_value=subprocess.CompletedProcess([], 0, f"{group} S\n", ""),
        ):
            self.assertTrue(STATE.process_group_is_alive(group))

        with patch.object(STATE.sys, "platform", "darwin"), patch.object(
            STATE.os, "killpg", side_effect=PermissionError
        ), patch.object(
            STATE.subprocess,
            "run",
            return_value=subprocess.CompletedProcess([], 0, f"{group} Z\n", ""),
        ):
            self.assertFalse(STATE.process_group_is_alive(group))

    def test_profile_write_error_fails_coverage_even_when_command_succeeds(self) -> None:
        self.pass_preflight()
        command = (sys.executable, "-c", "print('LLVM Profile Error: Permission denied')")
        with patch.dict(STATE.STAGE_COMMANDS, {"coverage": command}):
            self.assertEqual(STATE.run_stage(self.repo, self.receipt, "coverage"), 1)
        receipt = STATE.load_receipt(self.repo, self.receipt)
        self.assertEqual(receipt["stages"]["coverage"]["state"], "failed")

    def test_failed_coverage_test_is_reproduced_before_retry(self) -> None:
        log = self.repo / "failure.log"
        log.write_text("test module::broken ... FAILED\n", encoding="utf-8")
        value = STATE.new_receipt(self.repo, self.receipt)
        value["coverage_failures"] = [{"log": str(log), "targets": [], "resolved_at": None}]
        identity = STATE.current_identity(self.repo, self.receipt)
        result = subprocess.CompletedProcess([], 0, "test module::broken ... ok\n", "")
        with patch.object(STATE.subprocess, "run", return_value=result) as run, patch.object(STATE, "current_identity", return_value=identity):
            STATE.reproduce_failed_tests(self.repo, self.receipt, value, *identity)
        self.assertEqual(STATE.coverage_restart_errors(value, *identity), [])
        self.assertIn("module::broken", run.call_args.args[0])
        self.assertEqual(run.call_args.kwargs["env"]["DEBUG"], "true")
        self.assertEqual(len(run.call_args_list), 1)
        self.assertTrue(STATE.coverage_restart_errors(value, identity[0], "different"))

    def test_failed_reproduction_cannot_reopen_coverage(self) -> None:
        log = self.repo / "failure.log"
        log.write_text("test module::broken ... FAILED\n", encoding="utf-8")
        value = STATE.new_receipt(self.repo, self.receipt)
        value["coverage_failures"] = [{"log": str(log), "targets": [], "resolved_at": None}]
        identity = STATE.current_identity(self.repo, self.receipt)
        with patch.object(STATE.subprocess, "run", return_value=subprocess.CompletedProcess([], 1, "", "")):
            STATE.reproduce_failed_tests(self.repo, self.receipt, value, *identity)
        self.assertTrue(STATE.coverage_restart_errors(value, *identity))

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
        self.assertEqual(STATE.run_stage(self.repo, self.receipt, "coverage-preflight", self.succeed), 0)

    def pass_focus(self, source: str = "crates/kdv/src/lib.rs") -> None:
        arguments = ["--package", "katana-document-viewer", "--lib", "--test-filter", "one_test", "--source", source]
        self.assertEqual(STATE.run_focus(self.repo, self.receipt, arguments, self.succeed), 0)

    def tearDown(self) -> None:
        self.temporary.cleanup()

    def test_missing_receipt_is_rejected(self) -> None:
        self.assertEqual(STATE.admission_errors(self.repo, self.receipt, ["check"]), ["verification receipt is missing"])

    def test_passed_stage_admits_same_source(self) -> None:
        result = STATE.run_stage(self.repo, self.receipt, "check", self.succeed)
        self.assertEqual(result, 0)
        self.assertEqual(STATE.admission_errors(self.repo, self.receipt, ["check"]), [])

    def test_failed_stage_is_rejected(self) -> None:
        STATE.run_stage(self.repo, self.receipt, "check", self.execute_failure)
        self.assertEqual(STATE.admission_errors(self.repo, self.receipt, ["check"]), ["required stage did not pass: check"])

    def test_source_edit_invalidates_passed_stage(self) -> None:
        STATE.run_stage(self.repo, self.receipt, "check", self.succeed)
        (self.repo / "crates/kdv/src/lib.rs").write_text("fn main() { println!(\"changed\"); }\n", encoding="utf-8")
        self.assertEqual(
            STATE.admission_errors(self.repo, self.receipt, ["check"]),
            ["verification receipt input digest does not match current source"],
        )

    def test_running_stage_is_rejected_after_abnormal_stop(self) -> None:
        receipt = STATE.new_receipt(self.repo, self.receipt)
        receipt["stages"] = {"check": {"state": "running", "command": list(STATE.STAGE_COMMANDS["check"])}}
        STATE.write_receipt(self.receipt, receipt)
        self.assertEqual(STATE.admission_errors(self.repo, self.receipt, ["check"]), ["required stage did not pass: check"])

    def start_external_receipt_locker(self) -> subprocess.Popen[str]:
        program = """
import importlib.util
from pathlib import Path
import sys
import time

spec = importlib.util.spec_from_file_location("external_state", sys.argv[1])
module = importlib.util.module_from_spec(spec)
assert spec and spec.loader
sys.modules[spec.name] = module
spec.loader.exec_module(module)
with module.receipt_lock(Path(sys.argv[2])):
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

    def test_dependent_stage_requires_prior_stage(self) -> None:
        STATE.write_receipt(self.receipt, STATE.new_receipt(self.repo, self.receipt))
        with self.assertRaisesRegex(ValueError, "required stage is missing"):
            STATE.run_stage(self.repo, self.receipt, "coverage", self.succeed)

    def test_release_admission_requires_check_and_coverage(self) -> None:
        self.pass_preflight()
        STATE.run_stage(self.repo, self.receipt, "check", self.succeed)
        self.assertEqual(STATE.admission_errors(self.repo, self.receipt, ["check", "coverage"]), [
            "required stage is missing: coverage"
        ])
        STATE.run_stage(self.repo, self.receipt, "coverage", self.succeed)
        self.assertEqual(STATE.admission_errors(self.repo, self.receipt, ["check", "coverage"]), [])

    def test_successful_coverage_can_run_again_for_clean_release(self) -> None:
        self.pass_preflight()
        self.assertEqual(STATE.run_stage(self.repo, self.receipt, "coverage", self.succeed), 0)
        self.assertEqual(STATE.run_stage(self.repo, self.receipt, "coverage", self.succeed), 0)

    def test_forged_command_is_rejected(self) -> None:
        self.pass_preflight()
        receipt = STATE.load_receipt(self.repo, self.receipt)
        stages = receipt["stages"]
        assert isinstance(stages, dict)
        stages["coverage-preflight"]["command"] = ["true"]
        STATE.write_receipt(self.receipt, receipt)
        self.assertEqual(
            STATE.admission_errors(self.repo, self.receipt, ["coverage-preflight"]),
            ["required stage command does not match registry: coverage-preflight"],
        )

    def test_edit_during_stage_fails_even_if_command_succeeds(self) -> None:
        def edit_source(_command: tuple[str, ...], _repo: Path) -> int:
            (self.repo / "crates/kdv/src/lib.rs").write_text("fn main() { println!(\"edited\"); }\n", encoding="utf-8")
            return 0

        self.assertEqual(STATE.run_stage(self.repo, self.receipt, "coverage-preflight", edit_source), 3)
        self.assertEqual(STATE.admission_errors(self.repo, self.receipt, ["coverage-preflight"]), [
            "verification receipt input digest does not match current source"
        ])

    def test_failed_coverage_cannot_repeat_without_new_preflight(self) -> None:
        self.pass_preflight()
        self.assertEqual(STATE.run_stage(self.repo, self.receipt, "coverage", self.execute_failure), 7)
        receipt = STATE.load_receipt(self.repo, self.receipt)
        failures = receipt["coverage_failures"]
        assert isinstance(failures, list)
        failures[-1]["targets"] = ["crates/kdv/src/lib.rs"]
        STATE.write_receipt(self.receipt, receipt)
        with self.assertRaisesRegex(ValueError, "coverage already failed"):
            STATE.run_stage(self.repo, self.receipt, "coverage", self.succeed)
        (self.repo / "crates/kdv/src/lib.rs").write_text("fn main() { println!(\"fixed\"); }\n", encoding="utf-8")
        self.pass_preflight()
        with self.assertRaisesRegex(ValueError, "focused coverage must pass"):
            STATE.run_stage(self.repo, self.receipt, "coverage", self.succeed)
        self.pass_focus()
        self.assertEqual(STATE.run_stage(self.repo, self.receipt, "coverage", self.succeed), 0)

    def test_unrelated_focus_cannot_clear_multiple_failed_sources(self) -> None:
        receipt = STATE.new_receipt(self.repo, self.receipt)
        receipt["coverage_failures"] = [{"resolved_at": None, "targets": ["crates/kdv/src/lib.rs", "crates/kdv/src/other.rs"]}]
        STATE.write_receipt(self.receipt, receipt)
        self.pass_preflight()
        self.pass_focus("crates/kdv/src/other.rs")
        with self.assertRaisesRegex(ValueError, "crates/kdv/src/lib.rs"):
            STATE.run_stage(self.repo, self.receipt, "coverage", self.succeed)
        self.pass_focus("crates/kdv/src/lib.rs")
        self.assertEqual(STATE.run_stage(self.repo, self.receipt, "coverage", self.succeed), 0)

    def test_unknown_coverage_failure_stays_closed_after_focus(self) -> None:
        receipt = STATE.new_receipt(self.repo, self.receipt)
        receipt["coverage_failures"] = [{"resolved_at": None, "targets": []}]
        STATE.write_receipt(self.receipt, receipt)
        self.pass_preflight()
        with self.assertRaisesRegex(ValueError, "without extractable targets"):
            STATE.run_stage(self.repo, self.receipt, "coverage", self.succeed)
        self.pass_focus()
        with self.assertRaisesRegex(ValueError, "without extractable targets"):
            STATE.run_stage(self.repo, self.receipt, "coverage", self.succeed)

    def test_coverage_target_parser_collects_only_production_sources(self) -> None:
        output = """Uncovered Lines:
crates/kdv/src/lib.rs: 10
crates/kdv/src/other.rs: 12-13
crates/kdv/src/lib_tests.rs: 8
"""
        self.assertEqual(
            STATE.coverage_targets_from_output(self.repo, output),
            ["crates/kdv/src/lib.rs", "crates/kdv/src/other.rs"],
        )

    def test_coverage_summary_parser_collects_multiple_uncovered_sources(self) -> None:
        output = """crates/kdv/src/lib.rs  10  0  100.00%  2  1  50.00%  8  0  100.00%
crates/kdv/src/other.rs  10  0  100.00%  2  0  100.00%  8  1  87.50%
"""
        self.assertEqual(
            STATE.coverage_targets_from_output(self.repo, output),
            ["crates/kdv/src/lib.rs", "crates/kdv/src/other.rs"],
        )

    def test_coverage_log_parser_supports_explicit_and_summary_forms(self) -> None:
        log = self.repo / "coverage.log"
        log.write_text(
            "Uncovered Lines:\ncrates/kdv/src/lib.rs: 8\n"
            "crates/kdv/src/other.rs  10  0  100.00%  2  1  50.00%  8  0  100.00%\n",
            encoding="utf-8",
        )
        self.assertEqual(
            STATE.coverage_targets_from_log(self.repo, log),
            ["crates/kdv/src/lib.rs", "crates/kdv/src/other.rs"],
        )

    def test_coverage_start_admission_requires_focus_for_fixture_failure(self) -> None:
        receipt = STATE.new_receipt(self.repo, self.receipt)
        receipt["coverage_failures"] = [{"resolved_at": None, "targets": ["crates/kdv/src/lib.rs"]}]
        STATE.write_receipt(self.receipt, receipt)
        self.pass_preflight()
        self.assertEqual(
            STATE.coverage_wrapper_start_errors(self.repo, self.receipt),
            ["coverage previously failed; focused coverage must pass for: crates/kdv/src/lib.rs"],
        )
        self.pass_focus()
        self.assertEqual(STATE.coverage_wrapper_start_errors(self.repo, self.receipt), [])

    def test_coverage_start_admission_rejects_stale_running_coverage(self) -> None:
        self.pass_preflight()
        receipt = STATE.load_receipt(self.repo, self.receipt)
        stages = receipt["stages"]
        assert isinstance(stages, dict)
        stages["coverage"] = {"state": "running", "command": list(STATE.STAGE_COMMANDS["coverage"])}
        STATE.write_receipt(self.receipt, receipt)
        self.assertEqual(
            STATE.coverage_start_errors(self.repo, self.receipt),
            ["coverage is already running or was interrupted"],
        )

    def test_live_prior_coverage_is_not_overwritten_by_wrapper_retry(self) -> None:
        self.pass_preflight()
        receipt = STATE.load_receipt(self.repo, self.receipt)
        stages = receipt["stages"]
        assert isinstance(stages, dict)
        stages["coverage"] = {
            "state": "running",
            "command": list(STATE.STAGE_COMMANDS["coverage"]),
            "runner_pid": os.getpid(),
        }
        STATE.write_receipt(self.receipt, receipt)
        with self.assertRaisesRegex(ValueError, "process has not exited"):
            STATE.run_stage(self.repo, self.receipt, "coverage", self.succeed)
        recovered = STATE.load_receipt(self.repo, self.receipt)
        recovered_stages = recovered["stages"]
        assert isinstance(recovered_stages, dict)
        self.assertEqual(recovered_stages["coverage"]["state"], "running")
        self.assertEqual(recovered["coverage_failures"], [])

    def test_stale_running_coverage_becomes_fail_closed_history_before_source_reset(self) -> None:
        self.pass_preflight()
        receipt = STATE.load_receipt(self.repo, self.receipt)
        stages = receipt["stages"]
        assert isinstance(stages, dict)
        stages["coverage"] = {
            "state": "running",
            "command": list(STATE.STAGE_COMMANDS["coverage"]),
            "runner_pid": 999_999_999,
        }
        STATE.write_receipt(self.receipt, receipt)
        with self.assertRaisesRegex(ValueError, "without extractable targets"):
            STATE.run_stage(self.repo, self.receipt, "coverage", self.succeed)
        recorded = STATE.load_receipt(self.repo, self.receipt)
        failures = recorded["coverage_failures"]
        assert isinstance(failures, list)
        self.assertEqual(len(failures), 1)
        self.assertEqual(failures[0]["reason"], "coverage was interrupted before its process exit was collected")

        # A preflight on changed sources replaces the stage receipt, but must
        # preserve the recorded interruption so it cannot reopen coverage.
        (self.repo / "crates/kdv/src/lib.rs").write_text("fn main() { println!(\"changed\"); }\n", encoding="utf-8")
        self.pass_preflight()
        preserved = STATE.load_receipt(self.repo, self.receipt)
        preserved_failures = preserved["coverage_failures"]
        assert isinstance(preserved_failures, list)
        self.assertEqual(len(preserved_failures), 1)
        with self.assertRaisesRegex(ValueError, "without extractable targets"):
            STATE.run_stage(self.repo, self.receipt, "coverage", self.succeed)

    def test_advisory_lock_blocks_concurrent_retry_then_stale_coverage_is_reconciled(self) -> None:
        self.pass_preflight()
        receipt = STATE.load_receipt(self.repo, self.receipt)
        stages = receipt["stages"]
        assert isinstance(stages, dict)
        stages["coverage"] = {
            "state": "running",
            "command": list(STATE.STAGE_COMMANDS["coverage"]),
            "runner_pid": 999_999_999,
        }
        STATE.write_receipt(self.receipt, receipt)
        process = self.start_external_receipt_locker()
        try:
            with self.assertRaisesRegex(ValueError, "already in use"):
                STATE.run_stage(self.repo, self.receipt, "coverage", self.succeed)
            process.terminate()
            process.wait(timeout=10)
            # The operating system releases the advisory lock after the owner
            # dies, but the old coverage state is still converted to a
            # fail-closed failure before another coverage command can begin.
            with self.assertRaisesRegex(ValueError, "without extractable targets"):
                STATE.run_stage(self.repo, self.receipt, "coverage", self.succeed)
            recovered = STATE.load_receipt(self.repo, self.receipt)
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
            STATE.run_stage(self.repo, self.receipt, "coverage", abort)
        aborted = STATE.load_receipt(self.repo, self.receipt)
        aborted_stages = aborted["stages"]
        assert isinstance(aborted_stages, dict)
        self.assertEqual(aborted_stages["coverage"]["state"], "aborted")
        aborted_failures = aborted["coverage_failures"]
        assert isinstance(aborted_failures, list)
        self.assertEqual(len(aborted_failures), 1)

        (self.repo / "crates/kdv/src/lib.rs").write_text("fn main() { println!(\"fixed\"); }\n", encoding="utf-8")
        self.pass_preflight()
        preserved = STATE.load_receipt(self.repo, self.receipt)
        preserved_failures = preserved["coverage_failures"]
        assert isinstance(preserved_failures, list)
        self.assertEqual(len(preserved_failures), 1)
        with self.assertRaisesRegex(ValueError, "without extractable targets"):
            STATE.run_stage(self.repo, self.receipt, "coverage", self.succeed)

    def test_coverage_start_admission_allows_only_live_wrapper_token(self) -> None:
        self.pass_preflight()
        receipt = STATE.load_receipt(self.repo, self.receipt)
        stages = receipt["stages"]
        assert isinstance(stages, dict)
        stages["coverage"] = {
            "state": "running",
            "command": list(STATE.STAGE_COMMANDS["coverage"]),
            "admission_token": "internal-token",
            "runner_pid": __import__("os").getpid(),
        }
        STATE.write_receipt(self.receipt, receipt)
        self.assertEqual(STATE.coverage_start_errors(self.repo, self.receipt), ["coverage is already running or was interrupted"])
        with patch.dict(__import__("os").environ, {"KDV_COVERAGE_ADMISSION_TOKEN": "internal-token"}):
            self.assertEqual(STATE.coverage_start_errors(self.repo, self.receipt), [])

    def test_direct_coverage_admission_requires_wrapper_state(self) -> None:
        self.pass_preflight()
        self.assertEqual(
            STATE.coverage_start_errors(self.repo, self.receipt),
            ["coverage must be started by verification wrapper"],
        )

    def test_just_fixture_allows_internal_admission_and_rejects_external_admission(self) -> None:
        (self.repo / "Justfile").write_text(
            "set shell := [\"python3\", \"-c\"]\n"
            "coverage-preflight:\n    pass\n"
            "_check:\n    pass\n"
            "_coverage:\n"
            f"    from pathlib import Path; import os, subprocess, sys, time; Path('tmp/token').write_text(os.environ.get('KDV_COVERAGE_ADMISSION_TOKEN', '')); Path('tmp/entered').write_text('1'); time.sleep(1); subprocess.run([sys.executable, r'{MODULE_PATH}', '--repo', r'{self.repo}', '--receipt', r'{self.receipt}', 'admit', '--coverage-start'], check=True)\n",
            encoding="utf-8",
        )
        self.assertEqual(STATE.run_stage(self.repo, self.receipt, "coverage-preflight"), 0)
        results: list[int] = []
        runner = threading.Thread(target=lambda: results.append(STATE.run_stage(self.repo, self.receipt, "coverage")))
        runner.start()
        entered = self.repo / "tmp/entered"
        for _ in range(40):
            if entered.exists():
                break
            time.sleep(0.05)
        entered_ok = entered.exists()
        external = subprocess.run(
            [sys.executable, str(MODULE_PATH), "--repo", str(self.repo), "--receipt", str(self.receipt), "admit", "--coverage-start"],
            cwd=self.repo, check=False, capture_output=True, text=True,
        )
        runner.join(timeout=10)
        self.assertTrue(entered_ok)
        self.assertFalse(runner.is_alive())
        self.assertEqual(external.returncode, 2)
        self.assertIn("already running", external.stderr)
        self.assertEqual(results, [0], (self.repo / "tmp/token").read_text())
        self.assertTrue((self.repo / "tmp/token").read_text())

    @unittest.skipUnless(os.name == "posix", "process-group fixture requires POSIX signals")
    def test_process_tree_cleanup_stops_child_and_grandchild(self) -> None:
        """中断したcoverageがCargo相当の孫プロセスを残さないことを確認する。"""
        grandchild_pid_file = self.repo / "tmp" / "grandchild.pid"
        grandchild_pid_file.parent.mkdir(parents=True)
        program = (
            "import pathlib, subprocess, sys, time; "
            "child = subprocess.Popen([sys.executable, '-c', "
            "'import signal, time; signal.signal(signal.SIGTERM, signal.SIG_IGN); time.sleep(60)']); "
            "pathlib.Path(sys.argv[1]).write_text(str(child.pid)); "
            "time.sleep(60)"
        )
        process = subprocess.Popen(
            [sys.executable, "-c", program, str(grandchild_pid_file)],
            start_new_session=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            text=True,
        )
        try:
            for _ in range(60):
                if grandchild_pid_file.exists():
                    break
                time.sleep(0.05)
            self.assertTrue(grandchild_pid_file.exists())
            grandchild_pid = int(grandchild_pid_file.read_text(encoding="utf-8"))
            STATE.terminate_process_tree(process, timeout=1.0)
            self.assertIsNotNone(process.poll())
            for _ in range(60):
                if not STATE.process_is_alive(grandchild_pid):
                    break
                time.sleep(0.05)
            else:
                self.fail("coverage grandchild remained alive after process-tree cleanup")
        finally:
            if process.poll() is None:
                STATE.terminate_process_tree(process, timeout=1.0)
            if process.stdout is not None:
                process.stdout.close()

    @unittest.skipUnless(os.name == "posix", "process-group fixture requires POSIX signals")
    def test_process_tree_cleanup_collects_descendant_after_direct_child_exit(self) -> None:
        """直下の子終了後もstdoutを保持する孫プロセスを終了できることを確認する。"""
        grandchild_pid_file = self.repo / "tmp" / "grandchild-after-parent.pid"
        grandchild_pid_file.parent.mkdir(parents=True)
        program = (
            "import pathlib, subprocess, sys; "
            "subprocess.Popen([sys.executable, '-c', "
            "'import pathlib, sys, time; pathlib.Path(sys.argv[1]).write_text(str(__import__(\"os\").getpid())); time.sleep(60)', "
            "sys.argv[1]]);"
        )
        process = subprocess.Popen(
            [sys.executable, "-c", program, str(grandchild_pid_file)],
            start_new_session=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
        )
        try:
            self.assertEqual(process.wait(timeout=5), 0)
            for _ in range(60):
                if grandchild_pid_file.exists():
                    break
                time.sleep(0.05)
            self.assertTrue(grandchild_pid_file.exists())
            grandchild_pid = int(grandchild_pid_file.read_text(encoding="utf-8"))
            STATE.terminate_process_tree(process, timeout=1.0)
            for _ in range(60):
                if not STATE.process_is_alive(grandchild_pid):
                    break
                time.sleep(0.05)
            else:
                self.fail("stdout-holding descendant remained alive after direct child exit")
        finally:
            if process.poll() is None:
                STATE.terminate_process_tree(process, timeout=1.0)
            if process.stdout is not None:
                process.stdout.close()

    @unittest.skipUnless(os.name == "posix", "wrapper process-group fixture requires POSIX signals")
    def test_wrapper_sigint_collects_stdout_holding_grandchild(self) -> None:
        """wrapperへのSIGINTでstdoutを保持する孫プロセスも終了する。"""
        pid_file = self.repo / "tmp" / "wrapper-grandchild.pid"
        (self.repo / "Justfile").write_text(
            'set shell := ["python3", "-c"]\n'
            'coverage-preflight:\n    pass\n'
            '_coverage:\n    import subprocess, sys; '
            'subprocess.Popen([sys.executable, "hold_stdout.py"])\n',
            encoding="utf-8",
        )
        (self.repo / "hold_stdout.py").write_text(
            "import os, pathlib, time\n"
            "pathlib.Path('tmp/wrapper-grandchild.pid').write_text(str(os.getpid()))\n"
            "time.sleep(60)\n",
            encoding="utf-8",
        )
        self.assertEqual(STATE.run_stage(self.repo, self.receipt, "coverage-preflight"), 0)
        wrapper = subprocess.Popen(
            [sys.executable, str(MODULE_PATH), "--repo", str(self.repo), "--receipt", str(self.receipt), "run", "--stage", "coverage"],
            cwd=self.repo,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
        )
        try:
            for _ in range(100):
                if pid_file.exists():
                    break
                time.sleep(0.05)
            self.assertTrue(pid_file.exists())
            grandchild_pid = int(pid_file.read_text(encoding="utf-8"))
            wrapper.send_signal(signal.SIGINT)
            self.assertNotEqual(wrapper.wait(timeout=10), 0)
            self.assertEqual(STATE.load_receipt(self.repo, self.receipt)["stages"]["coverage"]["state"], "aborted")
            for _ in range(100):
                if not STATE.process_is_alive(grandchild_pid):
                    break
                time.sleep(0.05)
            self.assertFalse(STATE.process_is_alive(grandchild_pid))
        finally:
            if wrapper.poll() is None:
                wrapper.send_signal(signal.SIGINT)
                wrapper.wait(timeout=10)
            if wrapper.stdout is not None:
                wrapper.stdout.close()

    def test_focus_requires_fixed_coverage_arguments(self) -> None:
        self.pass_preflight()
        with self.assertRaisesRegex(ValueError, "unsupported"):
            STATE.run_focus(self.repo, self.receipt, ["--help"], self.succeed)

    def test_focus_rejects_other_root_package_and_duplicate_arguments(self) -> None:
        self.pass_preflight()
        valid = ["--package", "katana-document-viewer", "--lib", "--test-filter", "one_test", "--source", "crates/kdv/src/lib.rs"]
        for arguments, message in (
            ([*valid, "--root", "/tmp"], "unsupported"),
            (["--package", "other", "--lib", "--test-filter", "one_test", "--source", "src.rs"], "package"),
            ([*valid, "--source", "crates/kdv/src/lib.rs"], "duplicate"),
            (["--package", "katana-document-viewer", "--lib", "--test-target", "unit", "--test-filter", "one_test", "--source", "crates/kdv/src/lib.rs"], "exactly one"),
        ):
            with self.assertRaisesRegex(ValueError, message):
                STATE.run_focus(self.repo, self.receipt, arguments, self.succeed)


if __name__ == "__main__":
    unittest.main()
