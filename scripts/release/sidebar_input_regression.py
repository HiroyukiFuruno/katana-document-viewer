"""Check disappearance of the selected Markdown file during a real Linux capture."""
from __future__ import annotations

import os
from pathlib import Path
import re
import select
import shutil
import signal
import subprocess
import time


def verify_missing_input(path: Path, result: subprocess.CompletedProcess, trace: str) -> str:
    if result.returncode != 1 or not all(value in result.stderr for value in (
        "FixtureIoError", 'operation: "metadata"', f'path: "{path}"', "NotFound",
    )):
        raise ValueError(f"unexpected sidebar input failure ({result.returncode}): {result.stderr[-2000:]}")
    # フォント探索等の無関係な ENOENT は、入力の欠落を示す証拠にしない。
    calls = re.findall(
        rf'^(statx|newfstatat|stat)\((?:AT_FDCWD, )?"{re.escape(str(path))}", [^\n]*?\)\s+= (0|-1 ENOENT)\b',
        trace, re.MULTILINE,
    )
    if not calls or calls[0][1] != "0" or calls[-1][1] != "-1 ENOENT":
        raise ValueError(f"missing successful lookup followed by ENOENT for {path}: {calls}")
    return calls[-1][0]


def read_hover(pipe, deadline: float) -> bytes:
    data = bytearray()
    while True:
        remaining = deadline - time.monotonic()
        if remaining <= 0 or not select.select([pipe], [], [], remaining)[0]:
            raise TimeoutError("incomplete first sidebar image")
        chunk = os.read(pipe.fileno(), 65536)
        if not chunk:
            return bytes(data)
        data.extend(chunk)


def interrupt_after_hover(command: list[str], hover: Path, selected: Path) -> subprocess.CompletedProcess:
    import fcntl

    # PNG 全体より小さいパイプを使い、一覧取得後・クリック前にだけ入力を外す。
    os.mkfifo(hover)
    with os.fdopen(os.open(hover, os.O_RDONLY | os.O_NONBLOCK), "rb", buffering=0) as pipe:
        capacity = fcntl.fcntl(pipe, fcntl.F_SETPIPE_SZ, 4096)
        deadline = time.monotonic() + 60
        with hover.with_suffix(".stderr").open("w+") as errors, subprocess.Popen(
            command, stdout=subprocess.DEVNULL, stderr=errors, start_new_session=True
        ) as process:
            try:
                if not select.select([pipe], [], [], 60)[0]:
                    raise TimeoutError("no first sidebar image")
                selected.unlink()
                data = read_hover(pipe, deadline)
                process.wait(timeout=max(0, deadline - time.monotonic()))
            finally:
                if process.poll() is None:
                    os.killpg(process.pid, signal.SIGKILL)
            errors.seek(0)
            stderr = errors.read()
    if len(data) <= capacity:
        raise ValueError(f"first sidebar image did not fill the pipe: {stderr[-2000:]}")
    hover.unlink()
    hover.write_bytes(data)
    return subprocess.CompletedProcess(command, process.returncode, "", stderr)


def check_input(command: list[str], folder: Path, images: list[Path], verify_frame) -> None:
    fixtures = shutil.copytree("assets/fixtures", folder / "fixtures")
    selected = fixtures / "katana/sample_basic.md"
    original = selected.read_bytes()
    trace = folder / "input.trace"
    capture = [*command, "--fixture-root", str(fixtures)]
    traced = ["strace", "-s", "4096", "-e", "trace=%file", "-o", str(trace), *capture]
    hover, *later = images
    failed = interrupt_after_hover(traced, hover, selected)
    syscall = verify_missing_input(selected, failed, trace.read_text(errors="replace"))
    verify_frame(hover)
    if any(path.exists() for path in later):
        raise ValueError("sidebar continued after the missing source")
    selected.write_bytes(original)
    hover.unlink()
    subprocess.run(capture, check=True, timeout=60)
    for path in images:
        verify_frame(path)
    print(f"sidebar regression: sample_basic.md {syscall} ENOENT confirmed, same destination 5/5 PNGs")
