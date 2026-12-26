from __future__ import annotations
import os
import secrets
import subprocess
import sys
from pathlib import Path
from typing import Callable
from verification_state_common import STAGE_COMMANDS, STAGE_PREREQUISITES
from verification_state_admission import admission_errors, coverage_wrapper_start_errors
from verification_state_coverage_diagnostics import coverage_restart_errors, coverage_targets_from_log, reproduce_failed_tests
from verification_state_identity import current_identity, load_receipt, new_receipt, receipt_lock, utc_now, write_receipt
from verification_state_coverage_diagnostics import unresolved_coverage_failure
from verification_state_process_lifecycle import append_interrupted_coverage_failure, reconcile_interrupted_coverage, terminate_process_tree


def focus_command(repo: Path, arguments: list[str]) -> tuple[str, ...]:
    return (sys.executable, str(repo / "scripts/coverage/focus.py"), *arguments)


def run_stage(
    repo: Path,
    receipt: Path,
    stage_name: str,
    execute: Callable[[tuple[str, ...], Path], int] | None = None,
) -> int:
    if stage_name not in STAGE_COMMANDS:
        raise ValueError(f"stage is not registered: {stage_name}")
    command = STAGE_COMMANDS[stage_name]
    required = list(STAGE_PREREQUISITES[stage_name])
    with receipt_lock(receipt):
        value = load_receipt(repo, receipt)
        interruption_errors = reconcile_interrupted_coverage(repo, receipt, value)
        if interruption_errors:
            raise ValueError("; ".join(interruption_errors))
        # Reconciliation adds an interruption record before a source mismatch
        # can replace the receipt.  Persist it now so the subsequent reset keeps
        # the failure history rather than silently discarding it.
        write_receipt(receipt, value)
        errors = admission_errors(repo, receipt, required) if required else []
        if errors:
            raise ValueError("; ".join(errors))
        value = load_receipt(repo, receipt)
        current_head, current_digest = current_identity(repo, receipt)
        if stage_name == "coverage":
            reproduce_failed_tests(repo, receipt, value, current_head, current_digest)
            write_receipt(receipt, value)
        same_source = value.get("head") == current_head and value.get("input_digest") == current_digest
        if stage_name == "coverage" and same_source:
            stages = value["stages"]
            assert isinstance(stages, dict)
            previous = stages.get(stage_name)
            if isinstance(previous, dict) and previous.get("state") == "failed" and coverage_restart_errors(value, current_head, current_digest):
                raise ValueError(
                    "coverage already failed for this source; change source and run focused coverage first"
                )
        if stage_name == "coverage":
            errors = coverage_wrapper_start_errors(repo, receipt)
            if errors:
                raise ValueError("; ".join(errors))
        if value.get("head") != current_head or value.get("input_digest") != current_digest:
            value = new_receipt(repo, receipt, value)
        stages = value["stages"]
        assert isinstance(stages, dict)
        stages[stage_name] = {
            "state": "running",
            "command": command,
            "head": current_head,
            "input_digest": current_digest,
            "started_at": utc_now(),
        }
        if stage_name == "coverage":
            stage = stages[stage_name]
            assert isinstance(stage, dict)
            stage["admission_token"] = secrets.token_urlsafe(24)
            stage["runner_pid"] = os.getpid()
        value["head"] = current_head
        value["input_digest"] = current_digest
        write_receipt(receipt, value)
        log: Path | None = None
        process: subprocess.Popen[str] | None = None
        profile_write_error = False
        try:
            if execute is None and stage_name == "coverage":
                log = receipt.parent / "coverage-logs" / f"coverage-{current_digest[:16]}-{utc_now().replace(':', '-')}.log"
                log.parent.mkdir(parents=True, exist_ok=True)
                environment = os.environ.copy()
                stage = stages[stage_name]
                assert isinstance(stage, dict)
                environment["KDV_COVERAGE_ADMISSION_TOKEN"] = str(stage["admission_token"])
                child_command = STAGE_COMMANDS[stage_name]
                with log.open("w", encoding="utf-8") as output:
                    process_options: dict[str, object] = {}
                    if os.name == "posix":
                        process_options["start_new_session"] = True
                    elif os.name == "nt":
                        process_options["creationflags"] = subprocess.CREATE_NEW_PROCESS_GROUP
                    process = subprocess.Popen(
                        child_command, cwd=repo, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                        text=True, bufsize=1, env=environment, **process_options,
                    )
                    stage["child_pid"] = process.pid
                    if os.name == "posix":
                        stage["process_group_id"] = process.pid
                    stage["log"] = str(log)
                    write_receipt(receipt, value)
                    assert process.stdout is not None
                    try:
                        for line in process.stdout:
                            if "LLVM Profile Error:" in line:
                                profile_write_error = True
                            sys.stdout.write(line)
                            sys.stdout.flush()
                            output.write(line)
                            output.flush()
                    finally:
                        process.stdout.close()
                    exit_code = process.wait()
                if exit_code == 0 and profile_write_error:
                    print("coverage failed: LLVM profile output could not be written", file=sys.stderr)
                    exit_code = 1
            else:
                exit_code = (
                    subprocess.run(command, cwd=repo, check=False).returncode
                    if execute is None
                    else execute(command, repo)
                )
        except BaseException as error:
            if process is not None and (os.name == "posix" or process.poll() is None):
                terminate_process_tree(process)
            stage = stages[stage_name]
            assert isinstance(stage, dict)
            stage.update({
                "state": "aborted",
                "error": type(error).__name__,
                "finished_at": utc_now(),
                "runner_exit_collected_at": utc_now(),
            })
            # This wrapper has caught the interruption and, if it owned a
            # child, waited for that process tree.  Do not mistake the still
            # live Python caller for a previous coverage runner on recovery.
            stage.pop("runner_pid", None)
            if stage_name == "coverage":
                append_interrupted_coverage_failure(repo, value, stage)
            write_receipt(receipt, value)
            raise
        stage = stages[stage_name]
        assert isinstance(stage, dict)
        finished_head, finished_digest = current_identity(repo, receipt)
        source_changed = (finished_head, finished_digest) != (current_head, current_digest)
        stage.update({
            "state": "passed" if exit_code == 0 and not source_changed else "failed",
            "exit_code": exit_code if not source_changed else 3,
            "finished_head": finished_head,
            "finished_input_digest": finished_digest,
            "finished_at": utc_now(),
        })
        if source_changed:
            stage["error"] = "source changed while stage was running"
        failures = value["coverage_failures"]
        assert isinstance(failures, list)
        if stage_name == "coverage" and stage["state"] == "failed":
            if log is None:
                log = receipt.parent / "coverage-logs" / f"coverage-{current_digest[:16]}-{utc_now().replace(':', '-')}.log"
                log.parent.mkdir(parents=True, exist_ok=True)
                log.touch()
            failures.append({
                "head": current_head,
                "input_digest": current_digest,
                "failed_at": utc_now(),
                "resolved_at": None,
                "targets": coverage_targets_from_log(repo, log),
                "log": str(log),
            })
        elif stage_name == "coverage" and stage["state"] == "passed":
            failure = unresolved_coverage_failure(value)
            if failure:
                failure["resolved_at"] = utc_now()
        write_receipt(receipt, value)
        return int(stage["exit_code"])
