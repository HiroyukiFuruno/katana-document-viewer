from __future__ import annotations
import os
import signal
import subprocess
import sys
import time
from pathlib import Path
from verification_state_coverage_diagnostics import coverage_targets_from_log
from verification_state_identity import utc_now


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
