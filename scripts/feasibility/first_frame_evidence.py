"""Validate #65 timing evidence for the public, reproducible inputs."""
from __future__ import annotations

import hashlib
import json
import math
import sys
from pathlib import Path

DIRECT = "issue65_docx_first_frame"
CACHE = "persistent_cache_contract"
WORKER = "kdv-office-worker"
STAGES = ("read", "session_open", "first_frame", "read_through_first_frame", "second_frame", "close")
FIXTURES = {
    "docx": Path("assets/fixtures/multi-format/representative.docx"),
    "pdf": Path("assets/reference/katana/pdf/sample.pdf"),
}


def digest(path: Path) -> str:
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def identity(path: Path) -> dict[str, object]:
    stat = path.stat()
    return {"path": str(path.resolve()), "device": stat.st_dev, "inode": stat.st_ino, "sha256": digest(path)}


def source_digest(root: Path) -> str:
    package = root / "crates/katana-document-viewer"
    sources = [root / "Cargo.toml", root / "Cargo.lock", package / "Cargo.toml", package / "build.rs"]
    for folder in ("src", "tests", "assets"):
        sources.extend(path for path in (package / folder).rglob("*") if path.is_file())
    state = hashlib.sha256()
    for path in sorted(sources):
        state.update(path.relative_to(root).as_posix().encode() + b"\0")
        state.update(bytes.fromhex(digest(path)))
    return state.hexdigest()


def artifacts(lines: str) -> dict[str, Path]:
    paths = {}
    for line in lines.splitlines():
        if not line.startswith("{"):
            continue
        item = json.loads(line)
        if item.get("reason") != "compiler-artifact" or not item.get("executable"):
            continue
        target = item["target"]
        name = target["name"]
        if name not in (DIRECT, CACHE, WORKER):
            continue
        kind = "bin" if name == WORKER else "test"
        if kind not in target["kind"] or item["profile"]["test"] != (kind == "test"):
            continue
        path = Path(item["executable"])
        if name in paths or not path.is_file():
            raise ValueError(f"ambiguous or invalid Cargo artifact: {name}")
        paths[name] = path.resolve()
    if set(paths) != {DIRECT, CACHE, WORKER}:
        raise ValueError("missing Cargo artifacts for first-frame measurement")
    return paths


def fields(line: str) -> dict[str, str]:
    return dict(part.split("=", 1) for part in line.split() if "=" in part)


def direct_times(output: str, worker: Path, revision: str) -> dict[str, int]:
    lines = [line for line in output.splitlines() if line.startswith("issue65 ")]
    if lines.count(f"issue65 stage=worker_config executable={worker}") != 1:
        raise ValueError("test did not use the selected worker")
    times = {}
    for line in lines:
        if line.startswith("issue65 stage=worker_config "):
            continue
        row = fields(line)
        stage = row.get("stage")
        if (stage not in STAGES or stage in times or row.get("status") != "ok"
                or row.get("source_revision") != revision or not row.get("elapsed_ms", "").isdigit()):
            raise ValueError(f"invalid or duplicate stage: {stage}")
        times[stage] = int(row["elapsed_ms"])
    if tuple(times) != STAGES:
        raise ValueError("missing or out-of-order stages")
    return times


def compare_frames(output: str) -> dict[str, dict[str, object]]:
    rows = {}
    stages = {"direct", "cache"}
    for line in output.splitlines():
        if not line.startswith("issue65 compare="):
            continue
        row = fields(line)
        if row.get("stage") != "frame" or row.get("compare") not in stages:
            continue
        label = row["compare"]
        sha = row.get("rgba_sha256", "")
        if label in rows or len(sha) != 64 or any(char not in "0123456789abcdef" for char in sha):
            raise ValueError("invalid or duplicate comparison frame")
        width, height, size = (row.get(key, "") for key in ("width", "height", "rgba_bytes"))
        if not all(value.isdigit() and int(value) > 0 for value in (width, height, size)):
            raise ValueError("invalid comparison frame dimensions")
        if int(width) * int(height) * 4 != int(size):
            raise ValueError("invalid RGBA byte length")
        times = {key: row.get(key, "") for key in ("read_us", "init_us", "open_us", "frame_us", "total_us")}
        if not all(v.isdecimal() for v in times.values()):
            raise ValueError("invalid comparison timing")
        durations = {k: int(v) for k, v in times.items()}
        if not 0 <= 2 * durations["total_us"] - sum(durations.values()) <= 3:
            raise ValueError("inconsistent comparison timing")
        rows[label] = {"rgba_sha256": sha, "width": int(width), "height": int(height), "rgba_bytes": int(size),
                       "source_revision": row["source_revision"], "timing": durations}
    if set(rows) != stages:
        raise ValueError("missing direct or cache comparison frame")
    if any(rows["direct"][key] != rows["cache"][key] for key in rows["direct"] if key != "timing"):
        raise ValueError("direct and cache frame evidence differs")
    return rows


def cache_times(output: str, fmt: str, hit: bool) -> list[dict]:
    rows = [fields(line) for line in output.splitlines() if line.startswith("KDV_CACHE_MEASURE ")]
    if len(rows) != 2:
        raise ValueError("missing cold, restart or warm observation")
    for row, mode, expected in zip(rows, ("process_open", "warm_reopen"), (hit, True)):
        if (row.get("format"), row.get("mode"), row.get("expected_hit")) != (fmt, mode, str(expected).lower()):
            raise ValueError("unexpected cache state")
        times = [float(row[key]) for key in ("acquire_seconds", "first_frame_seconds", "cycle_seconds")]
        if not all(math.isfinite(t) for t in times) or not 0 <= times[0] <= times[1] <= times[2]:
            raise ValueError("invalid frame timing")
    return rows


def trace_times(stderr: str, fmt: str, hit: bool) -> dict[str, list[int]]:
    stages = {}
    for line in stderr.splitlines():
        if line.startswith("[KDV_TRACE] stage="):
            row = fields(line)
            if "elapsed_ms" in row:
                if not row["elapsed_ms"].isdigit():
                    raise ValueError("invalid trace duration")
                stages.setdefault(row["stage"], []).append(int(row["elapsed_ms"]))
    required = {"pdf.decode"}
    if not hit:
        required.add("pdf.rasterize")
        if fmt == "docx":
            required.update(("office.conversion", "office.parse_layout"))
            if sys.platform != "win32":
                required.add("office.worker_wait")
    if not required.issubset(stages):
        raise ValueError(f"missing trace stages: {required - stages.keys()}")
    conversion = {"office.conversion", "office.parse_layout", "office.worker_wait", "office.worker_spawn"}
    if hit and (conversion | {"pdf.rasterize"}) & stages.keys():
        raise ValueError("cache hit unexpectedly repeated conversion or raster")
    return stages

def worker_entry_offsets(stderr: str) -> list[int]:
    """Signed wall-clock offsets between the parent spawn return and child main."""
    stamps = {"office.worker_spawn": [], "office.process_entry": []}
    for line in stderr.splitlines():
        if not line.startswith("[KDV_TRACE] stage="):
            continue
        row = fields(line)
        stage = row.get("stage")
        if stage not in stamps:
            continue
        value = row.get("unix_ms", "")
        if not value.isdecimal():
            raise ValueError("unavailable worker timestamp")
        stamps[stage].append(int(value))
    spawns = stamps["office.worker_spawn"]
    entries = stamps["office.process_entry"]
    if not spawns or len(spawns) != len(entries):
        raise ValueError("incomplete worker entry trace")
    # 変換とラスタライズは直列。子が先にログを出す場合も、負値をゼロに丸めない。
    return [entry - spawn for entry, spawn in zip(entries, spawns, strict=True)]
