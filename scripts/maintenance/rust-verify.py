#!/usr/bin/env python3
"""Own disposable outputs for an entire local KDV verification sequence."""

import argparse
import json
import os
from pathlib import Path
import runpy
import shutil
import signal
import subprocess
import sys
import tempfile
import time

from registry_cache import settings
from verification_recovery import PREFIX, TRACE_NAME, recover, register
from guard_build_cache_session import OWNER, TRACE, borrowing_output, check_lease, configured_output, share_lease
from guard_build_cache_session import PROTECTED_REFS, protected_outputs

SCOPED = runpy.run_path(str(Path(__file__).with_name("scoped-cargo.py")))
EXTERNAL = {"CI", "KDV_RELEASE_VERIFICATION", "RUST_VERIFY_SCRATCH_DIR", "CARGO_TARGET_DIR",
            "CARGO_BUILD_TARGET_DIR", "CARGO_BUILD_BUILD_DIR"}


def open_output(target: Path) -> bool:
    # 別セッションを作り継承 FD を閉じた子も、実行中のファイルを消す前に確認する。
    result = subprocess.run(["lsof", "-nP", "-F0pn"], capture_output=True, check=True, timeout=30)
    if not result.stdout.startswith(b"p"):
        raise ValueError("could not verify open files")
    prefix = os.fsencode(target)
    for field in result.stdout.split(b"\0"):
        # lsof -F0 は各レコードの末尾に改行を置く。ファイル名内の改行は残す。
        field = field.removeprefix(b"\n")
        if not field.startswith(b"n/"):
            continue
        path = field[1:]
        if sys.platform == "darwin" and path.startswith((b"/tmp/", b"/var/")):
            path = b"/private" + path
        if path == prefix or path.startswith(prefix + b"/"):
            return True
    return False


def wait_unused(target: Path) -> bool:
    deadline = time.monotonic() + SCOPED["JOB_DRAIN_TIMEOUT_SECONDS"]
    while open_output(target):
        if time.monotonic() >= deadline:
            return False
        time.sleep(0.2)
    return True


def run_owned(command, root, report):
    root.mkdir(parents=True, exist_ok=True)
    report["free_before"] = shutil.disk_usage(root).free
    env = os.environ.copy()
    protected = protected_outputs(env)
    # dev 検査だけで共有する。公開・計測・coverage は既存の出力先を維持する。
    env.update(settings(Path.cwd().resolve(), ["test"], env))
    directory = Path(tempfile.mkdtemp(prefix=PREFIX, dir=root)).resolve()
    stat = directory.lstat()
    target = directory / "target"
    # 内側の just が終了しても、外側の検証には次の利用者がいる。
    env[PROTECTED_REFS] = json.dumps([*protected, str(target)])
    report.update(target=str(target), registry_cache=env.get("SCCACHE_DIR"), reclaimed=False)
    env.update(CARGO_TARGET_DIR=str(target), CARGO_BUILD_TARGET_DIR=str(target),
               CARGO_BUILD_BUILD_DIR=str(target))
    lease = directory / SCOPED["LEASE"]
    lease.touch(mode=0o600)
    descriptor = SCOPED["acquire_lease"](lease, True)
    if descriptor is None:
        raise RuntimeError("could not own verification lease")
    share_lease(descriptor, lease, env)
    trace = directory / TRACE_NAME
    env[TRACE] = str(trace)
    report["owner_pid"] = os.getpid()
    process = None
    previous = {}
    interrupted = 0

    def forward(signum, _frame):
        nonlocal interrupted
        interrupted = interrupted or signum
        if process is not None:
            try:
                os.killpg(process.pid, signum)
            except ProcessLookupError:
                pass

    exclusive = None
    try:
        for sig in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
            previous[sig] = signal.signal(sig, forward)
        try:
            process = subprocess.Popen(command, env=env, start_new_session=True, pass_fds=(descriptor,))
            try:
                register(directory, stat, json.loads(env[OWNER]), process.pid)
            except OSError as error:
                # 子は開始済みなので回収待ちを途中で打ち切らない。
                report["registration_error"] = str(error)
            if interrupted:
                forward(interrupted, None)
            status = process.wait()
        except OSError as error:
            if process is not None:
                raise
            report["launch_error"] = str(error)
            status = 1
        finally:
            os.close(descriptor)
        report["child_status"] = status
        if process is not None:
            exclusive, _, _ = SCOPED["drain_posix_group"](
                lease, process.pid, SCOPED["JOB_DRAIN_TIMEOUT_SECONDS"])
        else:
            exclusive = SCOPED["acquire_lease"](lease, False)
        if exclusive is None or not wait_unused(target):
            raise RuntimeError("verification outputs still active or unverified")
        check_lease(exclusive, json.loads(env[OWNER]))
        if trace.exists():
            report["invocations"] = [json.loads(line) for line in trace.read_text().splitlines()]
        report["before_cleanup_bytes"] = SCOPED["allocated_bytes"](target)
        SCOPED["remove_owned"](directory, (stat.st_dev, stat.st_ino))
        report.update(reclaimed=True, retained_bytes=0, free_after=shutil.disk_usage(root).free)
        if interrupted:
            return 128 + interrupted
        return (128 - status if status < 0 else status) or int("registration_error" in report)
    finally:
        report["interrupted"] = interrupted
        if exclusive is not None:
            os.close(exclusive)
        for sig, handler in previous.items():
            signal.signal(sig, handler)


def verify(command, root, receipt):
    if os.name != "posix" or EXTERNAL.intersection(os.environ) or configured_output(Path.cwd()):
        with borrowing_output():
            return subprocess.call(command)
    if not shutil.rmtree.avoids_symlink_attacks or not shutil.which("lsof"):
        print("safe verification cleanup requires lsof and fd-based removal", file=sys.stderr)
        return 1
    receipt.parent.mkdir(parents=True, exist_ok=True)
    report = {"command": command}
    with receipt.open("x", encoding="utf-8") as output:
        try:
            report["recovered"] = recover(root, open_output, receipt.parent)
            return run_owned(command, root, report)
        except (OSError, RuntimeError, ValueError, subprocess.SubprocessError) as error:
            report["error"] = str(error)
            print(f"KDV verification: {error}", file=sys.stderr)
            return 1
        finally:
            json.dump(report, output, sort_keys=True)
            output.write("\n")
            print(f"KDV output receipt: {receipt}", file=sys.stderr)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--receipt", type=Path)
    parser.add_argument("--jobs", default="1")
    parser.add_argument("stage", choices=("check", "lint-test"))
    args = parser.parse_args()
    if not args.jobs.isdecimal() or int(args.jobs) < 1:
        parser.error("jobs must be positive")
    receipt = args.receipt or Path("tmp/verification") / f"outputs-{time.time_ns()}.json"
    command = ["just", f"JOBS={args.jobs}", "check" if args.stage == "check" else "_lint-test"]
    return verify(command, Path(tempfile.gettempdir()).resolve(), receipt)


if __name__ == "__main__":
    sys.exit(main())
