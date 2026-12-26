from __future__ import annotations
import argparse
import json
import os
import signal
import subprocess
import sys
import tempfile
import time
import uuid
from pathlib import Path
from scoped_cargo_common import ENTRYPOINT, JOB_DRAIN_TIMEOUT_SECONDS, LEASE, LIMIT_BYTES, MARKER, PREFIX
from scoped_cargo_resource_accounting import acquire_lease
from scoped_cargo_resource_accounting import allocated_bytes
from scoped_cargo_process_lifecycle import drain_posix_group
from scoped_cargo_process_lifecycle import drain_windows_job
from scoped_cargo_process_lifecycle import reap_posix
from scoped_cargo_process_lifecycle import reap_windows
from scoped_cargo_resource_accounting import remove_owned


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
    cache_settings = run_path(str(Path(ENTRYPOINT).with_name("registry_cache.py")))["settings"]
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
            process = subprocess.Popen([sys.executable, ENTRYPOINT, "--internal-child", str(gate), *args.cargo_args], env=env, creationflags=subprocess.CREATE_NEW_PROCESS_GROUP)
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
