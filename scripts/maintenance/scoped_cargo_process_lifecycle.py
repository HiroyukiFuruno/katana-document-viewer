from __future__ import annotations
import json
import os
import subprocess
import sys
import time
from pathlib import Path
from scoped_cargo_common import JOB_DRAIN_TIMEOUT_SECONDS, JOB_TERMINATION_TIMEOUT_SECONDS, LEASE, MARKER, PREFIX
from scoped_cargo_resource_accounting import acquire_lease
from scoped_cargo_resource_accounting import remove_owned


def group_is_alive(group: int) -> bool:
    try:
        os.killpg(group, 0)
    except ProcessLookupError:
        return False
    except PermissionError:
        if sys.platform != "darwin":
            return True
    rows = process_snapshot()
    if rows is None:
        return True
    members = [state for _, pgid, state in rows if pgid == group]
    return not members or any(not state.startswith("Z") for state in members)


def process_is_alive(pid: int) -> bool:
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    except PermissionError:
        return True
    rows = process_snapshot()
    if rows is None:
        return True
    states = [state for candidate, _, state in rows if candidate == pid]
    return len(states) != 1 or not states[0].startswith("Z")


def process_snapshot() -> list[tuple[int, int, str]] | None:
    """プロセス状態を確認できない場合は回収しない。"""
    if sys.platform == "linux":
        rows = []
        try:
            entries = list(Path("/proc").iterdir())
        except OSError:
            return None
        for entry in entries:
            if not entry.name.isdecimal():
                continue
            try:
                raw = (entry / "stat").read_text(encoding="utf-8", errors="surrogateescape")
                pid_text, rest = raw.split(" ", 1)
                close = rest.rfind(") ")
                if close < 0:
                    return None
                fields = rest[close + 2 :].split()
                rows.append((int(pid_text), int(fields[2]), fields[0]))
            except FileNotFoundError:
                continue
            except (OSError, UnicodeError, ValueError, IndexError):
                return None
        return rows
    if sys.platform == "darwin":
        try:
            result = subprocess.run(["ps", "-axo", "pid=,pgid=,stat="], check=True, capture_output=True, text=True, timeout=5)
            rows = []
            for line in result.stdout.splitlines():
                fields = line.split()
                if len(fields) < 3:
                    return None
                rows.append((int(fields[0]), int(fields[1]), fields[2]))
            return rows
        except (OSError, subprocess.SubprocessError, ValueError):
            return None
    return None


def wait_for_job_exit(active_processes, timeout: float, monitor=lambda _active: None) -> int:
    deadline = time.monotonic() + timeout
    while True:
        active = active_processes()
        monitor(active)
        if not active or time.monotonic() >= deadline:
            return active
        time.sleep(min(0.1, max(0.0, deadline - time.monotonic())))


def drain_posix_group(lease: Path, group: int, timeout: float, monitor=lambda _active: None) -> tuple[int | None, int, bool]:
    deadline = time.monotonic() + timeout
    while True:
        alive = group_is_alive(group)
        monitor(alive)
        exclusive = acquire_lease(lease, blocking=False)
        if exclusive is not None:
            if not group_is_alive(group):
                return exclusive, 0, False
            os.close(exclusive)
        if time.monotonic() >= deadline:
            return None, -1, True
        time.sleep(min(0.1, max(0.0, deadline - time.monotonic())))


def drain_windows_job(api, job, timeout=JOB_DRAIN_TIMEOUT_SECONDS, termination_timeout=JOB_TERMINATION_TIMEOUT_SECONDS, monitor=lambda _active: None):
    try:
        active = wait_for_job_exit(lambda: api.active_processes(job), timeout, monitor)
        if not active:
            return 0, False, None
        print(f"scoped-cargo: job drain timed out with {active} processes", file=sys.stderr)
        api.terminate(job, 1)
        active = wait_for_job_exit(lambda: api.active_processes(job), termination_timeout, monitor)
        return active, True, None
    except OSError as error:
        print(f"scoped-cargo: job drain failed: {error}", file=sys.stderr)
        return -1, True, str(error)


def reap_posix(root: Path) -> None:
    if os.name != "posix":
        return
    for directory in root.iterdir():
        if not directory.name.startswith(PREFIX) or directory.is_symlink() or not directory.is_dir():
            continue
        try:
            original = directory.lstat()
            marker = json.loads((directory / MARKER).read_text(encoding="utf-8"))
            if marker.get("version") != 1 or marker.get("name") != directory.name:
                continue
            owner = marker.get("owner_pid")
            if not isinstance(owner, int) or owner <= 0 or process_is_alive(owner):
                continue
            group = marker.get("process_group")
            if group is not None and (not isinstance(group, int) or group <= 0):
                continue
            descriptor = acquire_lease(directory / LEASE, blocking=False)
            if descriptor is None:
                continue
            try:
                current = directory.lstat()
                if (current.st_dev, current.st_ino) != (original.st_dev, original.st_ino):
                    continue
                if json.loads((directory / MARKER).read_text(encoding="utf-8")) != marker:
                    continue
                if process_is_alive(owner) or (group is not None and group_is_alive(group)):
                    continue
                remove_owned(directory, (original.st_dev, original.st_ino))
            finally:
                os.close(descriptor)
        except (OSError, ValueError, json.JSONDecodeError):
            continue


def reap_windows(root: Path) -> None:
    if os.name != "nt":
        return
    import scoped_cargo_windows

    for directory in root.iterdir():
        if not directory.name.startswith(PREFIX) or directory.is_symlink() or not directory.is_dir():
            continue
        try:
            original = directory.lstat()
            marker = json.loads((directory / MARKER).read_text(encoding="utf-8"))
            owner = marker.get("owner_pid")
            if marker.get("version") != 1 or marker.get("name") != directory.name:
                continue
            if not isinstance(owner, int) or owner <= 0 or not scoped_cargo_windows.owner_pid_exited(owner):
                continue
            if scoped_cargo_windows.named_job_active(directory.name):
                continue
            current = directory.lstat()
            if (current.st_dev, current.st_ino) != (original.st_dev, original.st_ino):
                continue
            if json.loads((directory / MARKER).read_text(encoding="utf-8")) != marker:
                continue
            if not scoped_cargo_windows.owner_pid_exited(owner) or scoped_cargo_windows.named_job_active(directory.name):
                continue
            remove_owned(directory, (original.st_dev, original.st_ino))
        except (OSError, ValueError, json.JSONDecodeError):
            continue
