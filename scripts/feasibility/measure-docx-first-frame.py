#!/usr/bin/env python3
"""Run #65 release probes without rebuilding the worker between observations."""
from __future__ import annotations

import argparse
import json
import os
import platform
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from first_frame_evidence import (
    CACHE, DIRECT, FIXTURES, WORKER, artifacts, cache_times, digest, direct_times,
    compare_frames, identity, source_digest, trace_times, worker_entry_offsets,
)

ROOT = Path(__file__).resolve().parents[2]
COMPARE = "issue65_compare_docx_first_frame"
CASES = {DIRECT: "issue65_docx_first_frame_timing", CACHE: "persistent_cache_process_step", COMPARE: "compare::issue65_docx_first_frame_compare_cache"}


def build(root: Path, cargo: str | None) -> tuple[dict[str, Path], list[str]]:
    prefix = [cargo] if cargo else [sys.executable, str(root / "scripts/maintenance/guard-build-cache.py"), "--", "cargo"]
    command = [*prefix, "test", "-j1", "--locked", "--release", "-p", "katana-document-viewer",
               "--test", DIRECT, "--test", CACHE, "--no-run", "--message-format=json"]
    result = subprocess.run(command, cwd=root, text=True, capture_output=True)
    if result.returncode:
        raise RuntimeError(result.stderr + result.stdout[-4000:])
    return artifacts(result.stdout), command


def execute(paths, test, worker, fmt, cache, hit, trace):
    fixture = ROOT / FIXTURES[fmt]
    revision = f"sha256:{digest(fixture)}"
    env = dict(os.environ, DEBUG="true" if trace else "false",
               KDV_ACCEPTANCE_WORKER=str(worker), KDV_CACHE_WORKER_NAME=str(worker),
               KDV_CACHE_INPUT=str(fixture), KDV_CACHE_FORMAT=fmt, KDV_CACHE_ROOT=str(cache),
               KDV_CACHE_REVISION=revision, KDV_CACHE_EXPECT_HIT=str(hit).lower())
    # 単一exact実行では継承した設定がlibtestの先頭診断行を隠すため除去する。
    env.pop("RUST_TEST_THREADS", None)
    command = [str(paths[test]), "--ignored", "--exact", CASES[test], "--nocapture"]
    result = subprocess.run(command, cwd=ROOT, env=env, text=True, capture_output=True)
    if result.returncode or "1 passed; 0 failed" not in result.stdout:
        raise RuntimeError(f"{test}/{fmt} failed: {result.stdout}\n{result.stderr}")
    row = {"stdout": result.stdout, "stderr": result.stderr}
    if test == DIRECT:
        row["stages_ms"] = direct_times(result.stdout, worker, revision)
    else:
        row["cache_times"] = cache_times(result.stdout, fmt, hit)
    if trace:
        row["trace_ms"] = trace_times(result.stderr, fmt, hit)
        if sys.platform == "darwin" and fmt == "docx" and not hit:
            row["entry_minus_spawn_ms"] = worker_entry_offsets(result.stderr)
    elif "[KDV_TRACE]" in result.stderr:
        raise ValueError("normal timing run emitted a debug trace")
    return row


def compare_execute(path, direct_worker, cache_worker, cache, order, trace):
    env = dict(os.environ, DEBUG="true" if trace else "false", KDV_ACCEPTANCE_DIRECT_WORKER=str(direct_worker),
               KDV_ACCEPTANCE_CACHE_WORKER=str(cache_worker), KDV_ISSUE65_COMPARE_CACHE=str(cache),
               KDV_ISSUE65_COMPARE_ORDER=order)
    env.pop("RUST_TEST_THREADS", None)
    command = [str(path), "--ignored", "--exact", CASES[COMPARE], "--nocapture"]
    result = subprocess.run(command, cwd=ROOT, env=env, text=True, capture_output=True)
    if result.returncode or "1 passed; 0 failed" not in result.stdout:
        raise RuntimeError(f"{COMPARE} failed: {result.stdout}\n{result.stderr}")
    frames = compare_frames(result.stdout)
    if list(frames)[0] + "-first" != order or frames["direct"]["source_revision"] != "sha256:" + digest(ROOT / FIXTURES["docx"]):
        raise ValueError("comparison order or source mismatch")
    row = {"stdout": result.stdout, "stderr": result.stderr, "order": order, "frames": frames}
    if trace:
        row["trace_ms"] = trace_times(result.stderr, "docx", False)
    elif "[KDV_TRACE]" in result.stderr:
        raise ValueError("normal comparison emitted a debug trace")
    return row


def verify_inputs(paths, original):
    if {name: identity(path) for name, path in paths.items()} != original:
        raise ValueError("input or executable identity changed during measurement")


def cache_pair(paths, worker, fmt, directory, trace):
    cache = directory / fmt
    return {
        "empty": execute(paths, CACHE, worker, fmt, cache, False, trace),
        "restart": execute(paths, CACHE, worker, fmt, cache, True, trace),
    }


def trial(paths, fresh, trace):
    with tempfile.TemporaryDirectory(prefix="kdv-first-frame-") as temp:
        directory = Path(temp)
        worker = paths[WORKER]
        if fresh:
            worker = directory / worker.name
            shutil.copyfile(paths[WORKER], worker)
            worker.chmod(0o755)
        before = identity(worker)
        if before["sha256"] != digest(paths[WORKER]):
            raise ValueError("unexpected worker content")
        row = {"worker": before, "fresh_copy": fresh, "trace": trace}
        if not fresh:
            row["direct"] = execute(paths, DIRECT, worker, "docx", None, False, trace)
            row["pdf"] = cache_pair(paths, worker, "pdf", directory, trace)
        row["docx"] = cache_pair(paths, worker, "docx", directory, trace)
        verify_inputs({WORKER: worker}, {WORKER: before})
        return row


def measure(output: Path, runs: int, cargo: str | None, fresh_copies: int, compare_runs: int = 0, compare_trace: bool = False):
    if output.exists():
        raise ValueError("refusing to overwrite an existing report")
    if runs < 1 or fresh_copies < 0 or compare_runs < 0 or not output.parent.is_dir():
        raise ValueError("invalid trial counts or missing output directory")
    source = source_digest(ROOT)
    paths, command = build(ROOT, cargo)
    paths.update({name: ROOT / path for name, path in FIXTURES.items()})
    paths["runner"] = Path(__file__).resolve()
    paths["evidence"] = paths["runner"].with_name("first_frame_evidence.py")
    original = {name: identity(path) for name, path in paths.items()}
    if source_digest(ROOT) != source:
        raise ValueError("source changed during build")
    report = {
        "build_command": command, "inputs": original, "source_sha256": source,
        "lock_sha256": digest(ROOT / "Cargo.lock"), "platform": platform.platform(),
        "scope": "release; empty document cache, same-process warm reopen and restart; OS cache uncontrolled",
        "runs": [], "diagnostics": [], "comparison_runs": [], "comparison_diagnostics": [],
    }
    progress = output.with_name(output.name + ".partial")
    with progress.open("x", encoding="utf-8") as checkpoint:
        collect(paths, original, report, runs, fresh_copies, checkpoint, compare_runs, compare_trace)
    if source_digest(ROOT) != source:
        raise ValueError("source changed during measurement")
    with output.open("x", encoding="utf-8") as stream:
        json.dump(report, stream, indent=2)
        stream.write("\n")
    progress.unlink()


def compare_trial(paths, directory, index, trace):
    direct_worker = directory / f"worker-direct-{index}{paths[WORKER].suffix}"
    cache_worker = directory / f"worker-cache-{index}{paths[WORKER].suffix}"
    for target in (direct_worker, cache_worker):
        shutil.copyfile(paths[WORKER], target)
        target.chmod(0o755)
    originals = {"direct_worker": identity(direct_worker), "cache_worker": identity(cache_worker)}
    source_hash = identity(paths[WORKER])["sha256"]
    if (originals["direct_worker"]["sha256"] != source_hash
            or originals["cache_worker"]["sha256"] != source_hash or direct_worker.samefile(cache_worker)):
        raise ValueError("comparison workers are not distinct byte-identical copies")
    row = compare_execute(paths[DIRECT], direct_worker, cache_worker, directory / f"cache-{index}", "cache-first" if index % 2 else "direct-first", trace)
    verify_inputs({"direct_worker": direct_worker, "cache_worker": cache_worker}, originals)
    row["workers"] = originals
    return row


def collect(paths, original, report, runs, fresh_copies, checkpoint, compare_runs=0, compare_trace=False):
    for count, fresh in ((runs, False), (fresh_copies, True)):
        if not count:
            continue
        for index in range(count + 1):
            row = trial(paths, fresh, trace=index == count)
            verify_inputs(paths, original)
            report["diagnostics" if row["trace"] else "runs"].append(row)
            checkpoint.write(json.dumps(row) + "\n")
            checkpoint.flush()
    for index in range(compare_runs + int(compare_trace)):
        trace = index == compare_runs
        with tempfile.TemporaryDirectory(prefix="kdv-first-frame-compare-") as temp:
            row = compare_trial(paths, Path(temp), index, trace)
            verify_inputs(paths, original)
        report["comparison_diagnostics" if trace else "comparison_runs"].append(row)
        checkpoint.write(json.dumps(row) + "\n")
        checkpoint.flush()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--runs", type=int, default=3)
    parser.add_argument("--fresh-copies", type=int, default=0)
    parser.add_argument("--compare-runs", type=int, default=0)
    parser.add_argument("--compare-trace", action="store_true")
    parser.add_argument("--cargo", help="explicit Cargo executable (defaults to the KDV capacity guard)")
    measure(**vars(parser.parse_args()))
