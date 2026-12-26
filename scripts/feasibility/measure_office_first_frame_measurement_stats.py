from __future__ import annotations
import hashlib
import math
import platform
import statistics
from pathlib import Path
from measure_office_first_frame_common import ACCEPTANCE_FIRST_FRAME_PATTERN, LINUX_RSS_PATTERN, MACOS_RSS_PATTERN, SHA256_PATTERN, TRACE_PATTERN


def percentile(samples: list[int], fraction: float) -> int:
    if not samples:
        raise ValueError("cannot calculate a percentile without samples")
    if not 0 < fraction <= 1:
        raise ValueError(f"percentile fraction must be in (0, 1], got {fraction}")
    ordered = sorted(samples)
    return ordered[math.ceil(len(ordered) * fraction) - 1]


def summarize(samples: list[int]) -> dict[str, int]:
    return {
        "minimum": min(samples),
        "p50": int(statistics.median(samples)),
        "p95": percentile(samples, 0.95),
        "maximum": max(samples),
    }


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def normalized_sha256(value: str) -> str:
    normalized = value.lower()
    if not SHA256_PATTERN.fullmatch(normalized):
        raise ValueError("expected SHA-256 must be 64 lowercase hexadecimal characters")
    return normalized


def parse_stage_elapsed(text: str) -> dict[str, int]:
    stages: dict[str, int] = {}
    for match in TRACE_PATTERN.finditer(text):
        stage = match.group("stage")
        stages[stage] = stages.get(stage, 0) + int(match.group("elapsed"))
    return stages


def parse_stage_occurrences(text: str) -> dict[str, int]:
    occurrences: dict[str, int] = {}
    for match in TRACE_PATTERN.finditer(text):
        stage = match.group("stage")
        occurrences[stage] = occurrences.get(stage, 0) + 1
    return occurrences


def parse_first_frame_elapsed_ms(text: str) -> list[int]:
    return [
        int(match.group("elapsed"))
        for match in ACCEPTANCE_FIRST_FRAME_PATTERN.finditer(text)
    ]


def parse_peak_rss_bytes(text: str) -> int | None:
    macos = [int(match.group("bytes")) for match in MACOS_RSS_PATTERN.finditer(text)]
    linux = [
        int(match.group("kilobytes")) * 1024
        for match in LINUX_RSS_PATTERN.finditer(text)
    ]
    values = macos + linux
    return max(values) if values else None


def time_prefix(time_binary: str) -> list[str]:
    if platform.system() == "Darwin":
        return [time_binary, "-l"]
    return [time_binary, "-v"]
