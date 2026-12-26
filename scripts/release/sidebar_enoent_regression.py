"""Reproduce the partial large-sidebar output under the release preflight's Xvfb."""

from __future__ import annotations

import os
from pathlib import Path
import re
import struct
import subprocess
import sys
import tempfile

if __package__:
    from .sidebar_input_regression import check_input
else:
    from sidebar_input_regression import check_input

STAGES = ("-file-hover", "-file-click", "-settings-hover", "", "-settings-click")


def verify_failure(path: Path, result: subprocess.CompletedProcess, trace: str) -> None:
    if result.returncode != 1 or not all(part in result.stderr for part in (
        "operation=create-png", f"output_path={path} source=", "os error 2"
    )):
        raise ValueError(f"unexpected sidebar failure ({result.returncode}): {result.stderr[-2000:]}")
    pattern = rf'^openat\(AT_FDCWD, "{re.escape(str(path))}", [^\n]*O_CREAT[^\n]*\)\s+= -1 ENOENT\b'
    if not re.search(pattern, trace, re.MULTILINE):
        raise ValueError(f"missing openat ENOENT for {path}")


def verify_frame(path: Path) -> None:
    data = path.read_bytes()
    if data[:8] != b"\x89PNG\r\n\x1a\n" or data[16:24] != struct.pack(">II", 2048, 1496):
        raise ValueError(f"invalid large sidebar frame: {path}")
    if not data.endswith(bytes.fromhex("0000000049454e44ae426082")):
        raise ValueError(f"incomplete large sidebar frame: {path}")
    subprocess.run(["magick", "-regard-warnings", str(path), "null:"], check=True, timeout=30)


def check(binary: Path, folder: Path) -> None:
    images = [folder / f"sidebar{stage}.png" for stage in STAGES]
    hover, click, *later = images
    command = [str(binary.resolve(strict=True)), "--window-sidebar-screenshot-smoke",
               "--width", "2048", "--height", "1496", "--screenshot-output", str(folder / "sidebar.png")]
    inputs = folder / "input"
    inputs.mkdir()
    check_input([*command[:-1], str(inputs / "sidebar.png")], inputs,
                [inputs / image.name for image in images], verify_frame)
    # 既存の参照や成果物に触れず、2枚目の作成時だけ親ディレクトリ欠落を再現する。
    click.symlink_to(folder / "absent" / click.name)
    trace = folder / "first.trace"
    result = subprocess.run(["strace", "-s", "4096", "-e", "trace=openat", "-o", str(trace), *command],
                            capture_output=True, text=True, timeout=60)
    verify_failure(click, result, trace.read_text(errors="replace"))
    verify_frame(hover)
    if any(image.exists() for image in later):
        raise ValueError("sidebar continued after the failed file click")
    click.unlink()
    hover.unlink()
    subprocess.run(command, check=True, timeout=60)
    for path in images:
        verify_frame(path)
    print("sidebar regression: file-click openat ENOENT confirmed, same destination 5/5 PNGs")


def main(binary: Path) -> None:
    if not (sys.platform == "linux" and os.environ.get("GITHUB_ACTIONS") == "true"
            and os.environ.get("RUNNER_ENVIRONMENT") == "github-hosted"
            and os.environ.get("GITHUB_WORKFLOW") == "release-preflight" and os.environ.get("DISPLAY")):
        raise RuntimeError("requires the hosted Linux release-preflight Xvfb session")
    with tempfile.TemporaryDirectory(prefix="kdv-sidebar-", dir=os.environ["RUNNER_TEMP"]) as folder:
        check(binary, Path(folder))


if __name__ == "__main__":
    main(Path(sys.argv[1]))
