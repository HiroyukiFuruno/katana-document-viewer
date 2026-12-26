from __future__ import annotations

import os
import signal
import subprocess
import sys
import time
import unittest
from unittest.mock import patch

import verification_state_common as common
import verification_state_admission as admission
import verification_state_execution as execution
import verification_state_identity as receipts
import verification_state_process_lifecycle as processes
from test_verification_state_support import MODULE_PATH


class SignalCases:
    def test_coverage_start_admission_allows_only_live_wrapper_token(self) -> None:
        self.pass_preflight()
        receipt = receipts.load_receipt(self.repo, self.receipt)
        stages = receipt["stages"]
        assert isinstance(stages, dict)
        stages["coverage"] = {
            "state": "running",
            "command": list(common.STAGE_COMMANDS["coverage"]),
            "admission_token": "internal-token",
            "runner_pid": __import__("os").getpid(),
        }
        receipts.write_receipt(self.receipt, receipt)
        self.assertEqual(admission.coverage_start_errors(self.repo, self.receipt), ["coverage is already running or was interrupted"])
        with patch.dict(__import__("os").environ, {"KDV_COVERAGE_ADMISSION_TOKEN": "internal-token"}):
            self.assertEqual(admission.coverage_start_errors(self.repo, self.receipt), [])

    def test_direct_coverage_admission_requires_wrapper_state(self) -> None:
        self.pass_preflight()
        self.assertEqual(
            admission.coverage_start_errors(self.repo, self.receipt),
            ["coverage must be started by verification wrapper"],
        )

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
            processes.terminate_process_tree(process, timeout=1.0)
            self.assertIsNotNone(process.poll())
            for _ in range(60):
                if not processes.process_is_alive(grandchild_pid):
                    break
                time.sleep(0.05)
            else:
                self.fail("coverage grandchild remained alive after process-tree cleanup")
        finally:
            if process.poll() is None:
                processes.terminate_process_tree(process, timeout=1.0)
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
            processes.terminate_process_tree(process, timeout=1.0)
            for _ in range(60):
                if not processes.process_is_alive(grandchild_pid):
                    break
                time.sleep(0.05)
            else:
                self.fail("stdout-holding descendant remained alive after direct child exit")
        finally:
            if process.poll() is None:
                processes.terminate_process_tree(process, timeout=1.0)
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
        self.assertEqual(execution.run_stage(self.repo, self.receipt, "coverage-preflight"), 0)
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
            self.assertEqual(receipts.load_receipt(self.repo, self.receipt)["stages"]["coverage"]["state"], "aborted")
            for _ in range(100):
                if not processes.process_is_alive(grandchild_pid):
                    break
                time.sleep(0.05)
            self.assertFalse(processes.process_is_alive(grandchild_pid))
        finally:
            if wrapper.poll() is None:
                wrapper.send_signal(signal.SIGINT)
                wrapper.wait(timeout=10)
            if wrapper.stdout is not None:
                wrapper.stdout.close()
