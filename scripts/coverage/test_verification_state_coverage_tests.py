from __future__ import annotations

import subprocess
import sys
from unittest.mock import patch

import verification_state_common as common
import verification_state_admission as admission
import verification_state_execution as execution
import verification_state_identity as receipts
import verification_state_coverage_diagnostics as diagnostics
import verification_state_focus_execution as focus


class CoverageCases:
    def test_profile_write_error_fails_coverage_even_when_command_succeeds(self) -> None:
        self.pass_preflight()
        command = (sys.executable, "-c", "print('LLVM Profile Error: Permission denied')")
        with patch.dict(common.STAGE_COMMANDS, {"coverage": command}):
            self.assertEqual(execution.run_stage(self.repo, self.receipt, "coverage"), 1)
        receipt = receipts.load_receipt(self.repo, self.receipt)
        self.assertEqual(receipt["stages"]["coverage"]["state"], "failed")

    def test_failed_coverage_test_is_reproduced_before_retry(self) -> None:
        log = self.repo / "failure.log"
        log.write_text("test module::broken ... FAILED\n", encoding="utf-8")
        value = receipts.new_receipt(self.repo, self.receipt)
        value["coverage_failures"] = [{"log": str(log), "targets": [], "resolved_at": None}]
        identity = receipts.current_identity(self.repo, self.receipt)
        result = subprocess.CompletedProcess([], 0, "test module::broken ... ok\n", "")
        with patch.object(subprocess, "run", return_value=result) as run, patch.object(diagnostics, "current_identity", return_value=identity):
            diagnostics.reproduce_failed_tests(self.repo, self.receipt, value, *identity)
        self.assertEqual(diagnostics.coverage_restart_errors(value, *identity), [])
        self.assertIn("module::broken", run.call_args.args[0])
        self.assertEqual(run.call_args.kwargs["env"]["DEBUG"], "true")
        self.assertEqual(len(run.call_args_list), 1)
        self.assertTrue(diagnostics.coverage_restart_errors(value, identity[0], "different"))

    def test_failed_reproduction_cannot_reopen_coverage(self) -> None:
        log = self.repo / "failure.log"
        log.write_text("test module::broken ... FAILED\n", encoding="utf-8")
        value = receipts.new_receipt(self.repo, self.receipt)
        value["coverage_failures"] = [{"log": str(log), "targets": [], "resolved_at": None}]
        identity = receipts.current_identity(self.repo, self.receipt)
        with patch.object(subprocess, "run", return_value=subprocess.CompletedProcess([], 1, "", "")):
            diagnostics.reproduce_failed_tests(self.repo, self.receipt, value, *identity)
        self.assertTrue(diagnostics.coverage_restart_errors(value, *identity))

    def test_failed_coverage_cannot_repeat_without_new_preflight(self) -> None:
        self.pass_preflight()
        self.assertEqual(execution.run_stage(self.repo, self.receipt, "coverage", self.execute_failure), 7)
        receipt = receipts.load_receipt(self.repo, self.receipt)
        failures = receipt["coverage_failures"]
        assert isinstance(failures, list)
        failures[-1]["targets"] = ["crates/kdv/src/lib.rs"]
        receipts.write_receipt(self.receipt, receipt)
        with self.assertRaisesRegex(ValueError, "coverage already failed"):
            execution.run_stage(self.repo, self.receipt, "coverage", self.succeed)
        (self.repo / "crates/kdv/src/lib.rs").write_text("fn main() { println!(\"fixed\"); }\n", encoding="utf-8")
        self.pass_preflight()
        with self.assertRaisesRegex(ValueError, "focused coverage must pass"):
            execution.run_stage(self.repo, self.receipt, "coverage", self.succeed)
        self.pass_focus()
        self.assertEqual(execution.run_stage(self.repo, self.receipt, "coverage", self.succeed), 0)

    def test_unrelated_focus_cannot_clear_multiple_failed_sources(self) -> None:
        receipt = receipts.new_receipt(self.repo, self.receipt)
        receipt["coverage_failures"] = [{"resolved_at": None, "targets": ["crates/kdv/src/lib.rs", "crates/kdv/src/other.rs"]}]
        receipts.write_receipt(self.receipt, receipt)
        self.pass_preflight()
        self.pass_focus("crates/kdv/src/other.rs")
        with self.assertRaisesRegex(ValueError, "crates/kdv/src/lib.rs"):
            execution.run_stage(self.repo, self.receipt, "coverage", self.succeed)
        self.pass_focus("crates/kdv/src/lib.rs")
        self.assertEqual(execution.run_stage(self.repo, self.receipt, "coverage", self.succeed), 0)

    def test_unknown_coverage_failure_stays_closed_after_focus(self) -> None:
        receipt = receipts.new_receipt(self.repo, self.receipt)
        receipt["coverage_failures"] = [{"resolved_at": None, "targets": []}]
        receipts.write_receipt(self.receipt, receipt)
        self.pass_preflight()
        with self.assertRaisesRegex(ValueError, "without extractable targets"):
            execution.run_stage(self.repo, self.receipt, "coverage", self.succeed)
        self.pass_focus()
        with self.assertRaisesRegex(ValueError, "without extractable targets"):
            execution.run_stage(self.repo, self.receipt, "coverage", self.succeed)

    def test_coverage_target_parser_collects_only_production_sources(self) -> None:
        output = """Uncovered Lines:
crates/kdv/src/lib.rs: 10
crates/kdv/src/other.rs: 12-13
crates/kdv/src/lib_tests.rs: 8
"""
        self.assertEqual(
            diagnostics.coverage_targets_from_output(self.repo, output),
            ["crates/kdv/src/lib.rs", "crates/kdv/src/other.rs"],
        )

    def test_coverage_summary_parser_collects_multiple_uncovered_sources(self) -> None:
        output = """crates/kdv/src/lib.rs  10  0  100.00%  2  1  50.00%  8  0  100.00%
crates/kdv/src/other.rs  10  0  100.00%  2  0  100.00%  8  1  87.50%
"""
        self.assertEqual(
            diagnostics.coverage_targets_from_output(self.repo, output),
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
            diagnostics.coverage_targets_from_log(self.repo, log),
            ["crates/kdv/src/lib.rs", "crates/kdv/src/other.rs"],
        )

    def test_coverage_start_admission_requires_focus_for_fixture_failure(self) -> None:
        receipt = receipts.new_receipt(self.repo, self.receipt)
        receipt["coverage_failures"] = [{"resolved_at": None, "targets": ["crates/kdv/src/lib.rs"]}]
        receipts.write_receipt(self.receipt, receipt)
        self.pass_preflight()
        self.assertEqual(
            admission.coverage_wrapper_start_errors(self.repo, self.receipt),
            ["coverage previously failed; focused coverage must pass for: crates/kdv/src/lib.rs"],
        )
        self.pass_focus()
        self.assertEqual(admission.coverage_wrapper_start_errors(self.repo, self.receipt), [])

    def test_focus_requires_fixed_coverage_arguments(self) -> None:
        self.pass_preflight()
        with self.assertRaisesRegex(ValueError, "unsupported"):
            focus.run_focus(self.repo, self.receipt, ["--help"], self.succeed)

    def test_focus_group_requires_all_files_and_filters(self) -> None:
        targets = ["crates/kdv/src/lib.rs", "crates/kdv/src/other.rs"]
        record = receipts.new_receipt(self.repo, self.receipt)
        record["coverage_failures"] = [{"targets": targets}]
        receipts.write_receipt(self.receipt, record)
        self.pass_preflight()
        args = ["--package", "katana-document-viewer", "--lib", "--test-filter", "one", "two", "--source", *targets]
        for extra in ("../outside.rs", "crates/kdv/src/./lib.rs", "--root"):
            with self.assertRaises(ValueError):
                focus.run_focus(self.repo, self.receipt, [*args, extra], self.succeed)
        self.assertEqual(focus.run_focus(self.repo, self.receipt, args, self.execute_failure), 7)
        self.assertEqual(receipts.load_receipt(self.repo, self.receipt)["focuses"], {})
        self.assertTrue(admission.coverage_wrapper_start_errors(self.repo, self.receipt))
        self.assertEqual(focus.run_focus(self.repo, self.receipt, args, self.succeed), 0)
        observed = receipts.load_receipt(self.repo, self.receipt)["focuses"]
        self.assertEqual(sorted(observed), targets)
        self.assertEqual(observed[targets[0]], observed[targets[1]])
        self.assertEqual(admission.coverage_wrapper_start_errors(self.repo, self.receipt), [])
        (self.repo / targets[0]).write_text("fn changed() {}\n")
        self.assertTrue(admission.coverage_wrapper_start_errors(self.repo, self.receipt))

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
                focus.run_focus(self.repo, self.receipt, arguments, self.succeed)
