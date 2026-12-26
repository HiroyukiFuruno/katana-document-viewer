#!/usr/bin/env python3
"""Regression tests for the focused coverage diagnostic driver."""

from __future__ import annotations

import importlib.util
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch


MODULE_PATH = Path(__file__).with_name("focus.py")
SPEC = importlib.util.spec_from_file_location("focus", MODULE_PATH)
assert SPEC is not None and SPEC.loader is not None
focus = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(focus)


class FocusCoverageTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.source = self.root / "crates/kdv/src/example.rs"
        self.source.parent.mkdir(parents=True)
        self.source.write_text("pub fn example() {}\n")

    def tearDown(self) -> None:
        self.temp.cleanup()

    def args(self) -> list[str]:
        return ["--root", str(self.root), "--package", "kdv", "--lib", "--test-filter", "example", "--source", "crates/kdv/src/example.rs"]

    def write_lcov(self, lines: str) -> None:
        lcov = self.root / "target/coverage-focus/focus.lcov"
        lcov.parent.mkdir(parents=True)
        lcov.write_text(f"SF:{self.source}\n{lines}end_of_record\n")

    def write_lcov_document(self, document: str) -> None:
        lcov = self.root / "target/coverage-focus/focus.lcov"
        lcov.parent.mkdir(parents=True, exist_ok=True)
        lcov.write_text(document)

    def completed_with_lcov(self, lines: str, stdout: str = "running 1 test\n") -> subprocess.CompletedProcess[str]:
        def write(_: list[str], **__: object) -> subprocess.CompletedProcess[str]:
            self.write_lcov(lines)
            return subprocess.CompletedProcess([], 0, stdout, "")
        return write

    @patch.object(focus.subprocess, "run")
    def test_reports_uncovered_line_without_claiming_full_gate(self, run: unittest.mock.Mock) -> None:
        run.side_effect = self.completed_with_lcov("DA:1,1\nDA:2,0\n")
        self.assertEqual(focus.run(self.args()), 1)

    @patch.object(focus.subprocess, "run")
    def test_refuses_zero_test_filter(self, run: unittest.mock.Mock) -> None:
        run.return_value = subprocess.CompletedProcess([], 0, "running 0 tests\n", "")
        with self.assertRaisesRegex(ValueError, "zero tests"):
            focus.run(self.args())

    @patch.object(focus.subprocess, "run")
    def test_success_requires_source_lcov(self, run: unittest.mock.Mock) -> None:
        run.side_effect = self.completed_with_lcov("FN:1,example\nFNDA:1,example\nDA:1,1\n")
        self.assertEqual(focus.run(self.args()), 0)
        self.assertIn("cargo-guard", str(run.call_args.args[0][0]))
        self.assertNotIn("--target-dir", run.call_args.args[0])
        self.assertNotIn("--exact", run.call_args.args[0])
        self.assertEqual(
            Path(run.call_args.kwargs["env"]["CARGO_TARGET_DIR"]).resolve(),
            (self.root / "target/coverage-focus").resolve(),
        )

    def test_rejects_source_outside_repository(self) -> None:
        with self.assertRaises(ValueError):
            focus.production_source(self.root, "../outside.rs")

    @patch.object(focus.subprocess, "run")
    def test_detects_uncovered_function(self, run: unittest.mock.Mock) -> None:
        run.side_effect = self.completed_with_lcov("FN:1,example\nFN:2,missed\nFNDA:1,example\nFNDA:0,missed\nDA:1,1\n")
        self.assertEqual(focus.run(self.args()), 1)

    @patch.object(focus.subprocess, "run")
    def test_allows_zero_binary_when_another_binary_executed(self, run: unittest.mock.Mock) -> None:
        run.side_effect = self.completed_with_lcov("DA:1,1\n", "running 0 tests\nrunning 1 test\n")
        self.assertEqual(focus.run(self.args()), 0)

    @patch.object(focus.subprocess, "run")
    def test_stale_lcov_is_not_used_after_command_failure(self, run: unittest.mock.Mock) -> None:
        self.write_lcov("DA:1,1\n")
        run.return_value = subprocess.CompletedProcess([], 0, "running 1 test\n", "")
        with self.assertRaisesRegex(ValueError, "did not produce LCOV"):
            focus.run(self.args())

    def test_rejects_test_source(self) -> None:
        test_source = self.root / "crates/kdv/src/example_tests.rs"
        test_source.write_text("#[test] fn example() {}\n")
        with self.assertRaisesRegex(ValueError, "production Rust"):
            focus.production_source(self.root, "crates/kdv/src/example_tests.rs")

    @patch.object(focus.subprocess, "run")
    def test_refuses_when_test_output_has_no_execution_evidence(self, run: unittest.mock.Mock) -> None:
        run.side_effect = self.completed_with_lcov("DA:1,1\n", "test result: ok\n")
        with self.assertRaisesRegex(ValueError, "zero tests"):
            focus.run(self.args())

    @patch.object(focus.subprocess, "run")
    def test_refuses_missing_function_measurement(self, run: unittest.mock.Mock) -> None:
        run.side_effect = self.completed_with_lcov("FN:1,example\nDA:1,1\n")
        with self.assertRaisesRegex(ValueError, "omits FNDA"):
            focus.run(self.args())

    @patch.object(focus.subprocess, "run")
    def test_aggregates_relative_source_records(self, run: unittest.mock.Mock) -> None:
        def write(_: list[str], **__: object) -> subprocess.CompletedProcess[str]:
            self.write_lcov_document(
                "SF:crates/kdv/src/example.rs\nFN:1,example\nFNDA:0,example\nDA:1,0\nend_of_record\n"
                "SF:crates/kdv/src/example.rs\nFN:1,example\nFNDA:1,example\nDA:1,1\nend_of_record\n"
            )
            return subprocess.CompletedProcess([], 0, "running 1 test\n", "")
        run.side_effect = write
        self.assertEqual(focus.run(self.args()), 0)

    @patch.object(focus.subprocess, "run")
    def test_group_measures_each_file_in_one_execution(self, run: unittest.mock.Mock) -> None:
        other = self.source.with_name("other.rs")
        other.write_text("fn other() {}\n")
        args = [*self.args(), str(other)]
        args.insert(args.index("--source"), "second")

        def execute(command, **kwargs):
            self.assertEqual(command[-3:], ["--", "example", "second"])
            self.write_lcov_document(
                f"SF:{self.source}\nDA:1,1\nend_of_record\n"
                f"SF:{other}\nDA:1,1\nFN:1,other\nFNDA:{count},other\nend_of_record\n"
            )
            return subprocess.CompletedProcess(command, 0, output, "")

        run.side_effect = execute
        output = "running 2 tests\ntest example ... ok\ntest module::second ... ok\n"
        count = 1
        self.assertEqual(focus.run(args), 0)
        run.assert_called_once()
        count = 0
        self.assertEqual(focus.run(args), 1)
        output = "running 2 tests\ntest example ... ok\ntest second ... ignored\n"
        with self.assertRaisesRegex(ValueError, "no passed test for: second"):
            focus.run(args)

    @patch.object(focus.subprocess, "run")
    def test_group_rejects_missing_source_record(self, run: unittest.mock.Mock) -> None:
        other = self.source.with_name("other.rs")
        other.write_text("fn other() {}\n")
        run.side_effect = self.completed_with_lcov("DA:1,1\n", "running 1 test\ntest example ... ok\n")
        with self.assertRaisesRegex(ValueError, "other.rs: LCOV contains no executable lines"):
            focus.run([*self.args(), str(other)])


if __name__ == "__main__":
    unittest.main()
