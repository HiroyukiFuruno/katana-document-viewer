#!/usr/bin/env python3
"""Run a single Cargo build/check/test with an owned, disposable output directory."""

import argparse
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import uuid

PREFIX = "kdv-cargo-"
MARKER = ".kdv-scoped-cargo.json"
LEASE = ".lease"
LIMIT_BYTES = 40 * 1024 * 1024 * 1024
JOB_DRAIN_TIMEOUT_SECONDS = 30
JOB_TERMINATION_TIMEOUT_SECONDS = 5


def allocated_bytes(path: Path) -> int:
    total = 0
    seen = set()
    for directory, _, files in os.walk(path, followlinks=False):
        for name in files:
            try:
                info = (Path(directory) / name).lstat()
                if not (Path(directory) / name).is_symlink():
                    key = (info.st_dev, info.st_ino)
                    if info.st_ino and key in seen:
                        continue
                    if info.st_ino:
                        seen.add(key)
                    total += info.st_blocks * 512 if hasattr(info, "st_blocks") else info.st_size
            except FileNotFoundError:
                continue
    return total


def acquire_lease(path: Path, blocking: bool) -> int | None:
    if os.name != "posix":
        return None
    import fcntl

    flags = os.O_RDWR | getattr(os, "O_NOFOLLOW", 0)
    descriptor = os.open(path, flags)
    try:
        fcntl.flock(descriptor, fcntl.LOCK_EX | (0 if blocking else fcntl.LOCK_NB))
        return descriptor
    except BlockingIOError:
        os.close(descriptor)
        return None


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


def remove_owned(directory: Path, identity: tuple[int, int]) -> None:
    stat = directory.lstat()
    if directory.is_symlink() or (stat.st_dev, stat.st_ino) != identity:
        raise RuntimeError(f"owned output changed identity: {directory}")
    shutil.rmtree(directory)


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


def arguments() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path(tempfile.gettempdir()) / "kdv-scoped-cargo")
    parser.add_argument("--receipt", required=True, type=Path)
    parser.add_argument("--limit-bytes", type=int, default=LIMIT_BYTES)
    parser.add_argument("cargo_args", nargs=argparse.REMAINDER)
    result = parser.parse_args()
    if not 0 < result.limit_bytes <= LIMIT_BYTES:
        parser.error("limit must be positive and at most 40 GiB")
    if result.cargo_args[:1] == ["--"]:
        result.cargo_args = result.cargo_args[1:]
    before_separator = result.cargo_args[: result.cargo_args.index("--")] if "--" in result.cargo_args else result.cargo_args
    if not before_separator or before_separator[0] not in {"build", "check", "test"}:
        parser.error("only single-use cargo build, check or test is supported")
    if any(value in {"--target-dir", "--config", "-C"} or value.startswith(("--target-dir=", "--config=", "-C")) for value in before_separator):
        parser.error("output or configuration overrides are not supported")
    return result


def main() -> int:
    args = arguments()
    if args.receipt.exists() or not args.receipt.parent.is_dir():
        raise ValueError("receipt must be a new file in an existing directory")
    args.root.mkdir(parents=True, exist_ok=True)
    root = args.root.resolve(strict=True)
    reap_posix(root)
    reap_windows(root)
    name = PREFIX + uuid.uuid4().hex
    directory = root / name
    directory.mkdir(mode=0o700)
    info = directory.lstat()
    identity = (info.st_dev, info.st_ino)
    target = directory / "target"
    lease = directory / LEASE
    lease.touch(mode=0o600)
    marker = directory / MARKER
    marker.write_text(json.dumps({"version": 1, "name": name, "owner_pid": os.getpid(), "process_group": None}), encoding="utf-8")
    descriptor = -1
    if os.name == "posix":
        acquired = acquire_lease(lease, blocking=True)
        if acquired is None:
            raise RuntimeError("could not acquire owned output lease")
        descriptor = acquired
    elif os.name != "nt":
        raise RuntimeError("safe process-tree cleanup is unavailable on this platform")
    env = os.environ.copy()
    from runpy import run_path
    cache_settings = run_path(str(Path(__file__).with_name("registry_cache.py")))["settings"]
    env.update(cache_settings(Path.cwd().resolve(), args.cargo_args, env))
    env["CARGO_TARGET_DIR"] = str(target)
    env["CARGO_BUILD_BUILD_DIR"] = str(target)
    env.pop("CARGO_BUILD_TARGET_DIR", None)
    interrupted = 0
    previous = {}
    process = None
    job = None
    peak = 0
    exceeded = False
    termination_attempted = False
    try:
        if os.name == "posix":
            process = subprocess.Popen(["cargo", *args.cargo_args], env=env, start_new_session=True, pass_fds=(descriptor,))
        else:
            import scoped_cargo_windows

            job = scoped_cargo_windows.create_job(name)
            gate = directory / ".start"
            process = subprocess.Popen([sys.executable, __file__, "--internal-child", str(gate), *args.cargo_args], env=env, creationflags=subprocess.CREATE_NEW_PROCESS_GROUP)
            try:
                scoped_cargo_windows.assign(job, process._handle)
            except OSError:
                process.kill()
                process.wait()
                raise
            gate.touch()
        marker.write_text(json.dumps({"version": 1, "name": name, "owner_pid": os.getpid(), "process_group": process.pid}), encoding="utf-8")

        def forward(signum: int, _frame: object) -> None:
            nonlocal interrupted
            interrupted = interrupted or signum
            try:
                if os.name == "posix":
                    os.killpg(process.pid, signum)
                else:
                    scoped_cargo_windows.terminate(job, 128 + signum)
            except ProcessLookupError:
                pass

        forwarded_signals = (signal.SIGINT, signal.SIGTERM)
        if os.name == "posix":
            forwarded_signals += (signal.SIGHUP,)
        for signum in forwarded_signals:
            previous[signum] = signal.signal(signum, forward)
        while process.poll() is None:
            peak = max(peak, allocated_bytes(target))
            if peak > args.limit_bytes:
                exceeded = True
                termination_attempted = True
                if os.name == "posix":
                    try:
                        os.killpg(process.pid, signal.SIGKILL)
                    except ProcessLookupError:
                        pass
                else:
                    scoped_cargo_windows.terminate(job, 1)
                break
            time.sleep(0.1)
        returncode = process.wait()
        if os.name == "nt":
            process._handle.Close()
        peak = max(peak, allocated_bytes(target))
        exceeded = exceeded or peak > args.limit_bytes
        exclusive = None
        cleanup_timeout = False
        cleanup_error = None
        active = 0
        def monitor_drain(group_active):
            nonlocal peak, exceeded, termination_attempted, cleanup_error
            peak = max(peak, allocated_bytes(target))
            exceeded = exceeded or peak > args.limit_bytes
            if exceeded and group_active and not termination_attempted:
                termination_attempted = True
                if os.name == "posix":
                    try:
                        os.killpg(process.pid, signal.SIGKILL)
                    except ProcessLookupError:
                        pass
                    except OSError as error:
                        cleanup_error = str(error)
                else:
                    scoped_cargo_windows.terminate(job, 1)
        if os.name == "posix":
            os.close(descriptor)
            descriptor = -1
            exclusive, active, cleanup_timeout = drain_posix_group(
                lease, process.pid, JOB_DRAIN_TIMEOUT_SECONDS, monitor_drain
            )
            if cleanup_timeout:
                cleanup_error = cleanup_error or "process group or output lease is active or could not be verified"
                print(f"scoped-cargo: {cleanup_error}", file=sys.stderr)
        else:
            active, cleanup_timeout, cleanup_error = drain_windows_job(scoped_cargo_windows, job, monitor=monitor_drain)
        before_cleanup = allocated_bytes(target)
        peak = max(peak, before_cleanup)
        exceeded = exceeded or peak > args.limit_bytes
        try:
            if not active:
                remove_owned(directory, identity)
        finally:
            if exclusive is not None:
                os.close(exclusive)
        receipt = {"peak_bytes": peak, "peak_sampling_interval_seconds": 0.1, "before_cleanup_bytes": before_cleanup, "retained_bytes": before_cleanup if active else 0, "interrupted": interrupted, "limit_exceeded": exceeded, "cleanup_timeout": cleanup_timeout, "cleanup_error": cleanup_error, "active_processes": active}
        with args.receipt.open("x", encoding="utf-8") as stream:
            json.dump(receipt, stream, sort_keys=True)
            stream.write("\n")
        return 128 + interrupted if interrupted else (1 if exceeded or cleanup_timeout else returncode)
    finally:
        for signum, handler in previous.items():
            signal.signal(signum, handler)
        if descriptor >= 0:
            os.close(descriptor)
        if job is not None:
            scoped_cargo_windows.close(job)


def windows_child(gate: Path, cargo_args: list[str]) -> int:
    deadline = time.monotonic() + 30
    while not gate.exists():
        if time.monotonic() >= deadline:
            return 1
        time.sleep(0.05)
    return subprocess.call(["cargo", *cargo_args])


if __name__ == "__main__":
    if len(sys.argv) >= 3 and sys.argv[1] == "--internal-child" and os.name == "nt":
        sys.exit(windows_child(Path(sys.argv[2]), sys.argv[3:]))
    sys.exit(main())
