#!/usr/bin/env python3
"""Source-bound local verification receipts and admission control.

The receipt is written only by this command.  A successful stage is valid only
for the exact current source digest, so a later source edit cannot reuse it to
start an expensive verification step.
"""

from __future__ import annotations

import argparse
from contextlib import contextmanager
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import re
import secrets
import signal
import subprocess
import sys
import tempfile
import time
from typing import Callable, Iterator


SCHEMA_VERSION = 1
EXCLUDED_PREFIXES = (".git/", "target/", "tmp/")
STAGE_COMMANDS: dict[str, tuple[str, ...]] = {
    "coverage-preflight": ("just", "coverage-preflight"),
    "check": ("just", "_check"),
    "coverage": ("just", "_coverage"),
}
STAGE_PREREQUISITES: dict[str, tuple[str, ...]] = {
    "coverage-preflight": (),
    "check": (),
    # CIのcoverage workflowは既存の個別checkを実行済みであり、ここで全checkを
    # 重複実行しない。リリース工程は `admit --require check --require coverage` を使う。
    "coverage": ("coverage-preflight",),
}


def utc_now() -> str:
    return datetime.now(timezone.utc).replace(microsecond=0).isoformat().replace("+00:00", "Z")


def git_output(repo: Path, *command: str) -> str:
    return subprocess.run(
        ["git", *command], cwd=repo, check=True, capture_output=True, text=True, encoding="utf-8"
    ).stdout


def relevant_path(relative: str, receipt: Path, repo: Path) -> bool:
    if relative == receipt.relative_to(repo).as_posix():
        return False
    return not relative.startswith(EXCLUDED_PREFIXES)


def input_digest(repo: Path, receipt: Path) -> str:
    """Hash tracked and untracked source inputs while excluding generated outputs."""
    files = git_output(repo, "ls-files", "--cached", "--others", "--exclude-standard", "-z").split("\0")
    digest = hashlib.sha256()
    for relative in sorted(path for path in files if path and relevant_path(path, receipt, repo)):
        path = repo / relative
        if not path.is_file():
            continue
        digest.update(relative.encode("utf-8"))
        digest.update(b"\0")
        digest.update(path.read_bytes())
        digest.update(b"\0")
    return digest.hexdigest()


def head(repo: Path) -> str:
    return git_output(repo, "rev-parse", "HEAD").strip()


def new_receipt(repo: Path, receipt: Path, previous: dict[str, object] | None = None) -> dict[str, object]:
    return {
        "schema_version": SCHEMA_VERSION,
        "repository": str(repo),
        "head": head(repo),
        "input_digest": input_digest(repo, receipt),
        "stages": {},
        "coverage_failures": list(previous.get("coverage_failures", [])) if previous else [],
        "focuses": {},
    }


def load_receipt(repo: Path, receipt: Path) -> dict[str, object]:
    if not receipt.exists():
        return new_receipt(repo, receipt)
    try:
        value = json.loads(receipt.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise ValueError(f"invalid verification receipt: {error}") from error
    if not isinstance(value, dict) or value.get("schema_version") != SCHEMA_VERSION:
        raise ValueError("unsupported verification receipt schema")
    if not isinstance(value.get("stages"), dict):
        raise ValueError("verification receipt stages are invalid")
    if not isinstance(value.get("coverage_failures", []), list):
        raise ValueError("verification receipt coverage failure history is invalid")
    if not isinstance(value.get("focuses", {}), dict):
        raise ValueError("verification receipt focused coverage history is invalid")
    return value


def write_receipt(receipt: Path, value: dict[str, object]) -> None:
    receipt.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile("w", encoding="utf-8", dir=receipt.parent, delete=False) as output:
        json.dump(value, output, indent=2, sort_keys=True)
        output.write("\n")
        temporary = Path(output.name)
    os.replace(temporary, receipt)


@contextmanager
def receipt_lock(receipt: Path) -> Iterator[None]:
    lock = receipt.with_name(f"{receipt.name}.lock")
    lock.parent.mkdir(parents=True, exist_ok=True)
    descriptor = os.open(lock, os.O_CREAT | os.O_RDWR)
    acquired = False
    try:
        if os.name == "posix":
            import fcntl

            try:
                fcntl.flock(descriptor, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError as error:
                raise ValueError(f"verification receipt is already in use: {lock}") from error
        elif os.name == "nt":
            import msvcrt

            if os.fstat(descriptor).st_size == 0:
                os.write(descriptor, b"0")
            os.lseek(descriptor, 0, os.SEEK_SET)
            try:
                msvcrt.locking(descriptor, msvcrt.LK_NBLCK, 1)
            except OSError as error:
                raise ValueError(f"verification receipt is already in use: {lock}") from error
        else:
            raise ValueError(f"unsupported receipt lock platform: {os.name}")
        acquired = True
        os.ftruncate(descriptor, 0)
        os.write(descriptor, str(os.getpid()).encode("ascii"))
        yield
    finally:
        if acquired:
            if os.name == "posix":
                import fcntl

                fcntl.flock(descriptor, fcntl.LOCK_UN)
            elif os.name == "nt":
                import msvcrt

                os.lseek(descriptor, 0, os.SEEK_SET)
                msvcrt.locking(descriptor, msvcrt.LK_UNLCK, 1)
        os.close(descriptor)


def current_identity(repo: Path, receipt: Path) -> tuple[str, str]:
    return head(repo), input_digest(repo, receipt)


def focus_command(repo: Path, arguments: list[str]) -> tuple[str, ...]:
    return (sys.executable, str(repo / "scripts/coverage/focus.py"), *arguments)


def unresolved_coverage_failure(receipt: dict[str, object]) -> dict[str, object] | None:
    failures = receipt.get("coverage_failures", [])
    assert isinstance(failures, list)
    for failure in reversed(failures):
        if isinstance(failure, dict) and failure.get("resolved_at") is None:
            return failure
    return None


def focus_passed_for_current_source(receipt: dict[str, object], source: str, current_head: str, current_digest: str) -> bool:
    focuses = receipt.get("focuses", {})
    assert isinstance(focuses, dict)
    focus = focuses.get(source)
    return bool(
        isinstance(focus, dict)
        and focus.get("state") == "passed"
        and focus.get("exit_code") == 0
        and focus.get("head") == current_head
        and focus.get("input_digest") == current_digest
        and tuple(focus.get("command", ()))[:2] == (sys.executable, str(Path(receipt["repository"]) / "scripts/coverage/focus.py"))
    )


def coverage_targets_from_output(repo: Path, output: str) -> list[str]:
    targets: set[str] = set()
    for header in ("Uncovered Lines:", "Uncovered Functions:"):
        _, marker, tail = output.partition(header)
        if not marker:
            continue
        for matched in re.finditer(r"(?m)^(?P<path>.+?\.rs):(?:\s|\d)", tail):
            candidate = Path(matched.group("path"))
            path = (candidate if candidate.is_absolute() else repo / candidate).resolve()
            try:
                relative = path.relative_to(repo.resolve()).as_posix()
            except ValueError:
                continue
            if "/src/" in path.as_posix() and path.suffix == ".rs" and not path.name.endswith(("_test.rs", "_tests.rs")):
                targets.add(relative)
    for raw in output.splitlines():
        matched = re.match(
            r"^(?P<path>[\w./-]+\.rs)\s+\d+\s+\d+\s+\S+\s+\d+\s+(?P<function_miss>\d+)\s+\S+\s+\d+\s+(?P<line_miss>\d+)\s+\S+",
            raw.strip(),
        )
        if not matched or (int(matched.group("function_miss")) == 0 and int(matched.group("line_miss")) == 0):
            continue
        candidate = Path(matched.group("path"))
        paths = (repo / candidate, repo / "crates/katana-document-viewer/src" / candidate)
        for path in paths:
            path = path.resolve()
            try:
                relative = path.relative_to(repo.resolve()).as_posix()
            except ValueError:
                continue
            if path.is_file() and "/src/" in path.as_posix() and not path.name.endswith(("_test.rs", "_tests.rs")):
                targets.add(relative)
                break
    return sorted(targets)


def coverage_targets_from_log(repo: Path, log: Path) -> list[str]:
    """Parse a tee'd coverage log without retaining the complete output in memory."""
    targets: set[str] = set()
    uncovered_section = False
    with log.open(encoding="utf-8", errors="replace") as input_file:
        for raw in input_file:
            if raw.strip() in {"Uncovered Lines:", "Uncovered Functions:"}:
                uncovered_section = True
                continue
            if uncovered_section:
                named = re.match(r"^(?P<path>.+?\.rs):(?:\s|\d)", raw.strip())
                if named:
                    path = Path(named.group("path"))
                    path = (path if path.is_absolute() else repo / path).resolve()
                    try:
                        relative = path.relative_to(repo.resolve()).as_posix()
                    except ValueError:
                        relative = ""
                    if relative and path.is_file() and "/src/" in path.as_posix() and not path.name.endswith(("_test.rs", "_tests.rs")):
                        targets.add(relative)
            matched = re.match(
                r"^(?P<path>[\w./-]+\.rs)\s+\d+\s+\d+\s+\S+\s+\d+\s+(?P<function_miss>\d+)\s+\S+\s+\d+\s+(?P<line_miss>\d+)\s+\S+",
                raw.strip(),
            )
            if not matched or (int(matched.group("function_miss")) == 0 and int(matched.group("line_miss")) == 0):
                continue
            candidate = Path(matched.group("path"))
            for path in (repo / candidate, repo / "crates/katana-document-viewer/src" / candidate):
                path = path.resolve()
                try:
                    relative = path.relative_to(repo.resolve()).as_posix()
                except ValueError:
                    continue
                if path.is_file() and "/src/" in path.as_posix() and not path.name.endswith(("_test.rs", "_tests.rs")):
                    targets.add(relative)
                    break
    return sorted(targets)


def coverage_restart_errors(value: dict[str, object], current_head: str, current_digest: str) -> list[str]:
    failure = unresolved_coverage_failure(value)
    if not failure:
        return []
    targets = failure.get("targets", [])
    if isinstance(targets, list) and targets:
        missing = [source for source in targets if isinstance(source, str) and not focus_passed_for_current_source(value, source, current_head, current_digest)]
        if missing:
            return ["coverage previously failed; focused coverage must pass for: " + ", ".join(missing)]
        return []
    if failure.get("reproduced_head") == current_head and failure.get("reproduced_digest") == current_digest:
        return []
    return ["coverage failed without extractable targets; manual or unrelated focus cannot reopen coverage"]


def reproduce_failed_tests(repo: Path, receipt: Path, value: dict[str, object], head: str, digest: str) -> None:
    """Re-run identifiable failed coverage tests before allowing a full retry."""
    failure = unresolved_coverage_failure(value)
    if not failure or failure.get("targets"):
        return
    log = Path(str(failure.get("log", "")))
    if not log.is_file():
        return
    output = log.read_text(encoding="utf-8", errors="replace")
    names = sorted(set(re.findall(r"(?m)^test ([A-Za-z0-9_:]+) \.\.\. FAILED\s*$", output)))
    if not names:
        return
    commands = []
    for name in names:
        command = [str(repo / "scripts/maintenance/cargo-guard"), "llvm-cov", "-p", "katana-document-viewer", "--all-targets", "--all-features", "--locked", "--no-report", "--", name, "--exact"]
        print(f"Re-running failed coverage test: {name}", flush=True)
        environment = os.environ.copy()
        environment["DEBUG"] = "true"
        result = subprocess.run(command, cwd=repo, text=True, capture_output=True, check=False, env=environment)
        commands.append({"command": command, "exit_code": result.returncode})
        if result.returncode or f"test {name} ... ok" not in result.stdout:
            return
    if current_identity(repo, receipt) != (head, digest):
        return
    failure.update({"reproduced_head": head, "reproduced_digest": digest, "reproduction": commands})


def process_is_alive(pid: object) -> bool:
    """Return whether a persisted process identifier still belongs to a live process."""
    if not isinstance(pid, int) or pid <= 0:
        return False
    if sys.platform.startswith("linux"):
        try:
            state = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()[0]
            if state == "Z":
                return False
        except FileNotFoundError:
            return False
    if os.name == "nt":
        import ctypes
        from ctypes import wintypes

        kernel = ctypes.WinDLL("kernel32", use_last_error=True)
        kernel.OpenProcess.argtypes = (wintypes.DWORD, wintypes.BOOL, wintypes.DWORD)
        kernel.OpenProcess.restype = wintypes.HANDLE
        kernel.CloseHandle.argtypes = (wintypes.HANDLE,)
        kernel.GetExitCodeProcess.argtypes = (wintypes.HANDLE, ctypes.POINTER(wintypes.DWORD))
        kernel.GetExitCodeProcess.restype = wintypes.BOOL
        handle = kernel.OpenProcess(0x1000, False, pid)
        if not handle:
            return ctypes.get_last_error() == 5
        try:
            exit_code = wintypes.DWORD()
            return not kernel.GetExitCodeProcess(handle, ctypes.byref(exit_code)) or exit_code.value == 259
        finally:
            kernel.CloseHandle(handle)
    try:
        os.kill(pid, 0)
    except OSError:
        return False
    return True


def process_group_is_alive(process_group: int) -> bool:
    if sys.platform.startswith("linux"):
        for entry in Path("/proc").iterdir():
            if not entry.name.isdigit():
                continue
            try:
                fields = (entry / "stat").read_text().rsplit(")", 1)[1].split()
                if int(fields[2]) == process_group and fields[0] != "Z":
                    return True
            except FileNotFoundError:
                continue
        return False
    try:
        os.killpg(process_group, 0)
    except ProcessLookupError:
        return False
    except PermissionError:
        # macOSでは終了直後のprocess groupがEPERMになるため、psで生存プロセスを確認する。
        result = subprocess.run(
            ["ps", "-axo", "pgid=,stat="], check=False, capture_output=True, text=True
        )
        if result.returncode != 0:
            return True
        for line in result.stdout.splitlines():
            fields = line.split()
            if len(fields) >= 2 and fields[0].isdigit() and int(fields[0]) == process_group:
                if not fields[1].startswith("Z"):
                    return True
        return False
    return True


def coverage_processes_still_running(stage: dict[str, object]) -> list[str]:
    """Identify a prior wrapper, child, or POSIX process group that has not exited."""
    active: list[str] = []
    for field in ("runner_pid", "child_pid"):
        if process_is_alive(stage.get(field)):
            active.append(f"{field}={stage[field]}")
    process_group = stage.get("process_group_id")
    if os.name == "posix" and isinstance(process_group, int) and process_group > 0 and process_group_is_alive(process_group):
        active.append(f"process_group_id={process_group}")
    return active


def append_interrupted_coverage_failure(repo: Path, value: dict[str, object], stage: dict[str, object]) -> None:
    """Persist an incomplete coverage execution as a fail-closed recovery record."""
    if stage.get("interruption_recorded_at"):
        return
    log_value = stage.get("log")
    log = Path(log_value) if isinstance(log_value, str) else None
    targets = coverage_targets_from_log(repo, log) if log and log.is_file() else []
    failures = value["coverage_failures"]
    assert isinstance(failures, list)
    failures.append({
        "head": stage.get("head", value.get("head")),
        "input_digest": stage.get("input_digest", value.get("input_digest")),
        "failed_at": utc_now(),
        "resolved_at": None,
        "targets": targets,
        "log": str(log) if log else None,
        "reason": "coverage was interrupted before its process exit was collected",
    })
    stage["interruption_recorded_at"] = utc_now()


def reconcile_interrupted_coverage(repo: Path, receipt: Path, value: dict[str, object]) -> list[str]:
    """Fail closed on a prior interrupted execution after its process tree is gone.

    This is called while the receipt lock is held before a new stage can replace
    the old state.  A live process is never overwritten.  Once every persisted
    process has exited, the interruption becomes a normal failure record, which
    retains the existing focused-coverage recovery rules even after source edits.
    """
    stages = value["stages"]
    assert isinstance(stages, dict)
    stage = stages.get("coverage")
    if not isinstance(stage, dict) or stage.get("state") not in {"running", "aborted"}:
        return []
    active = coverage_processes_still_running(stage)
    if active:
        return ["coverage process has not exited: " + ", ".join(active)]
    append_interrupted_coverage_failure(repo, value, stage)
    return []


def admission_errors(repo: Path, receipt: Path, required: list[str]) -> list[str]:
    if not receipt.exists():
        return ["verification receipt is missing"]
    value = load_receipt(repo, receipt)
    current_head, current_digest = current_identity(repo, receipt)
    if value.get("head") != current_head:
        return ["verification receipt HEAD does not match current source"]
    if value.get("input_digest") != current_digest:
        return ["verification receipt input digest does not match current source"]
    errors: list[str] = []
    stages = value["stages"]
    assert isinstance(stages, dict)
    for name in required:
        stage = stages.get(name)
        if not isinstance(stage, dict):
            errors.append(f"required stage is missing: {name}")
        elif stage.get("state") != "passed" or stage.get("exit_code") != 0:
            errors.append(f"required stage did not pass: {name}")
        elif tuple(stage.get("command", ())) != STAGE_COMMANDS.get(name):
            errors.append(f"required stage command does not match registry: {name}")
        elif stage.get("head") != current_head or stage.get("input_digest") != current_digest:
            errors.append(f"required stage source does not match current source: {name}")
    return errors


def coverage_wrapper_start_errors(repo: Path, receipt: Path) -> list[str]:
    """Admission before the wrapper creates its own running coverage state."""
    errors = admission_errors(repo, receipt, ["coverage-preflight"])
    if errors:
        return errors
    value = load_receipt(repo, receipt)
    current_head, current_digest = current_identity(repo, receipt)
    return coverage_restart_errors(value, current_head, current_digest)


def coverage_start_errors(repo: Path, receipt: Path) -> list[str]:
    """Admission inside the wrapper's `just _coverage` child only."""
    errors = admission_errors(repo, receipt, ["coverage-preflight"])
    if errors:
        return errors
    value = load_receipt(repo, receipt)
    current_head, current_digest = current_identity(repo, receipt)
    stages = value["stages"]
    assert isinstance(stages, dict)
    coverage = stages.get("coverage")
    if not isinstance(coverage, dict) or coverage.get("state") != "running":
        return ["coverage must be started by verification wrapper"]
    token = os.environ.get("KDV_COVERAGE_ADMISSION_TOKEN", "")
    expected = coverage.get("admission_token")
    runner_alive = process_is_alive(coverage.get("runner_pid"))
    if not (isinstance(expected, str) and token and runner_alive and secrets.compare_digest(token, expected)):
        return ["coverage is already running or was interrupted"]
    return coverage_restart_errors(value, current_head, current_digest)


def terminate_process_tree(process: subprocess.Popen[str], timeout: float = 5.0) -> None:
    """Stop a coverage command and its descendants before releasing the lock."""
    if os.name == "posix":
        process_group = process.pid
        # 直下の子が終了しても孫がstdoutを保持するため、同じprocess groupを終了する。
        try:
            os.killpg(process_group, signal.SIGTERM)
        except ProcessLookupError:
            pass
        except PermissionError:
            if process_group_is_alive(process_group):
                raise
        try:
            process.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            pass
        if not process_group_is_alive(process_group):
            return
        try:
            os.killpg(process_group, signal.SIGKILL)
        except ProcessLookupError:
            return
        except PermissionError:
            if process_group_is_alive(process_group):
                raise
            return
        if process.poll() is None:
            process.wait(timeout=timeout)
        deadline = time.monotonic() + timeout
        while process_group_is_alive(process_group):
            if time.monotonic() >= deadline:
                raise RuntimeError("coverage process group remained alive after SIGKILL")
            time.sleep(0.05)
        return
    if os.name == "nt":
        subprocess.run(
            ["taskkill", "/PID", str(process.pid), "/T", "/F"],
            check=False,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        process.wait()
        return
    process.terminate()
    try:
        process.wait(timeout=timeout)
    except subprocess.TimeoutExpired:
        process.kill()
        process.wait()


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


def validate_focus_arguments(repo: Path, arguments: list[str]) -> None:
    """Accept only the KDV-local focus.py arguments, never a caller-provided root."""
    values: dict[str, str | bool] = {}
    index = 0
    value_options = {"--package", "--test-target", "--test-filter", "--source"}
    flag_options = {"--lib"}
    while index < len(arguments):
        option = arguments[index]
        if option in values or option not in value_options | flag_options:
            raise ValueError(f"unsupported or duplicate focused coverage argument: {option}")
        if option in flag_options:
            values[option] = True
            index += 1
            continue
        if index + 1 >= len(arguments) or arguments[index + 1].startswith("--"):
            raise ValueError(f"focused coverage argument requires a value: {option}")
        values[option] = arguments[index + 1]
        index += 2
    if values.get("--package") != "katana-document-viewer":
        raise ValueError("focused coverage package must be katana-document-viewer")
    if bool(values.get("--lib")) == ("--test-target" in values):
        raise ValueError("focused coverage requires exactly one of --lib or --test-target")
    test_filter = values.get("--test-filter")
    source_value = values.get("--source")
    if not isinstance(test_filter, str) or not test_filter.strip() or not isinstance(source_value, str):
        raise ValueError("focused coverage requires a non-empty --test-filter and --source")
    root = repo.resolve()
    source = (root / source_value).resolve()
    try:
        source.relative_to(root)
    except ValueError as error:
        raise ValueError("focused coverage source must remain inside KDV") from error
    if (
        source.suffix != ".rs"
        or not source.is_file()
        or "/src/" not in source.as_posix()
        or source.name.endswith("_test.rs")
        or source.name.endswith("_tests.rs")
    ):
        raise ValueError("focused coverage source must be a KDV production Rust file")


def focus_source(arguments: list[str]) -> str:
    return arguments[arguments.index("--source") + 1]


def run_focus(
    repo: Path,
    receipt: Path,
    arguments: list[str],
    execute: Callable[[tuple[str, ...], Path], int] | None = None,
) -> int:
    validate_focus_arguments(repo, arguments)
    with receipt_lock(receipt):
        errors = admission_errors(repo, receipt, ["coverage-preflight"])
        if errors:
            raise ValueError("; ".join(errors))
        value = load_receipt(repo, receipt)
        current_head, current_digest = current_identity(repo, receipt)
        command = focus_command(repo, arguments)
        stages = value["stages"]
        assert isinstance(stages, dict)
        stages["focus"] = {"state": "running", "command": list(command), "head": current_head, "input_digest": current_digest, "started_at": utc_now()}
        write_receipt(receipt, value)
        try:
            if execute is None:
                exit_code = subprocess.run(command, cwd=repo, check=False).returncode
            else:
                exit_code = execute(command, repo)
        except BaseException as error:
            focus = stages["focus"]
            assert isinstance(focus, dict)
            focus.update({"state": "aborted", "error": type(error).__name__, "finished_at": utc_now()})
            write_receipt(receipt, value)
            raise
        focus = stages["focus"]
        assert isinstance(focus, dict)
        finished_head, finished_digest = current_identity(repo, receipt)
        source_changed = (finished_head, finished_digest) != (current_head, current_digest)
        focus.update({"state": "passed" if exit_code == 0 and not source_changed else "failed", "exit_code": exit_code if not source_changed else 3, "finished_head": finished_head, "finished_input_digest": finished_digest, "finished_at": utc_now()})
        if source_changed:
            focus["error"] = "source changed while focused coverage was running"
        if focus["state"] == "passed":
            focuses = value["focuses"]
            assert isinstance(focuses, dict)
            focuses[focus_source(arguments)] = dict(focus)
        write_receipt(receipt, value)
        return int(focus["exit_code"])


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, default=Path.cwd())
    parser.add_argument("--receipt", type=Path, required=True)
    subparsers = parser.add_subparsers(dest="action", required=True)
    admit = subparsers.add_parser("admit")
    admit.add_argument("--require", action="append", default=[])
    admit.add_argument("--coverage-start", action="store_true")
    run = subparsers.add_parser("run")
    run.add_argument("--stage", required=True)
    focus = subparsers.add_parser("focus")
    focus.add_argument("arguments", nargs=argparse.REMAINDER)
    subparsers.add_parser("show")
    args = parser.parse_args()
    repo = args.repo.resolve()
    receipt = (args.receipt if args.receipt.is_absolute() else repo / args.receipt).resolve()
    try:
        if args.action == "admit":
            if args.coverage_start and args.require:
                raise ValueError("--coverage-start cannot be combined with --require")
            errors = coverage_start_errors(repo, receipt) if args.coverage_start else admission_errors(repo, receipt, args.require)
            if errors:
                raise ValueError("; ".join(errors))
            print("verification admission passed")
            return 0
        if args.action == "show":
            print(json.dumps(load_receipt(repo, receipt), indent=2, sort_keys=True))
            return 0
        if args.action == "focus":
            arguments = list(args.arguments)
            if arguments[:1] == ["--"]:
                arguments = arguments[1:]
            return run_focus(repo, receipt, arguments)
        return run_stage(repo, receipt, args.stage)
    except (OSError, subprocess.CalledProcessError, ValueError) as error:
        print(f"verification admission failed: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
