from __future__ import annotations
import hashlib
import re
from pathlib import Path
from measure_office_fidelity_runtime import require_tool, run
from measure_office_fidelity_runtime import FidelityError


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def image_dimensions(path: Path) -> tuple[int, int]:
    output = run([require_tool("identify"), "-format", "%w,%h", str(path)])
    match = re.fullmatch(r"(\d+),(\d+)", output.strip())
    if match is None:
        raise FidelityError(f"could not read raster dimensions for {path}: {output!r}")
    return int(match.group(1)), int(match.group(2))


def geometry_text(path: Path, *, fuzz: str | None = None) -> str:
    command = [require_tool("magick"), str(path)]
    if fuzz is not None:
        command.extend(["-fuzz", fuzz])
    command.extend(["-trim", "-format", "%@", "info:"])
    return run(command).strip()


def difference_bbox(candidate: Path, reference: Path) -> str:
    return run(
        [
            require_tool("magick"),
            str(candidate),
            str(reference),
            "-compose",
            "difference",
            "-composite",
            "-threshold",
            "5%",
            "-trim",
            "-format",
            "%@",
            "info:",
        ]
    ).strip()


def normalized_compare_metric(metric: str, candidate: Path, reference: Path) -> float:
    output = run(
        [require_tool("compare"), "-metric", metric, str(candidate), str(reference), "null:"],
        accepted_codes=(0, 1),
    )
    match = re.search(r"\((-?[0-9]+(?:\.[0-9]+)?)\)", output)
    if match is None:
        raise FidelityError(f"could not parse ImageMagick {metric} metric: {output!r}")
    return float(match.group(1))
