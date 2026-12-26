"""中断時に残った同一 checkout の一時出力だけを次回安全に回収する。"""

import json
import os
from pathlib import Path
import subprocess
import sys

from guard_build_cache_session import MARKER, PREFIX, check_lease, protected_outputs
from scoped_cargo_common import LEASE
from scoped_cargo_process_lifecycle import group_is_alive, process_is_alive
from scoped_cargo_resource_accounting import acquire_lease, allocated_bytes, remove_owned

TRACE_NAME = "cargo-output.jsonl"


def register(directory, original, owner, group):
    # 子の開始が確認できるまで印を残さない。不完全な起動を回収対象と推測しない。
    record = {
        "version": 1, "checkout": str(Path.cwd().resolve()), "directory": str(directory),
        "identity": [original.st_dev, original.st_ino], "owner": owner, "group": group,
    }
    with (directory / MARKER).open("x", encoding="utf-8") as stream:
        json.dump(record, stream)


def eligible(directory, record):
    info = directory.lstat()
    if directory.resolve(strict=True) != directory or info.st_uid != os.getuid():
        return False
    if (record["version"] != 1 or record["directory"] != str(directory)
            or record["checkout"] != str(Path.cwd().resolve())
            or record["identity"] != [info.st_dev, info.st_ino]
            or record["owner"]["lease"] != str(directory / LEASE)):
        return False
    pid, group = record["owner"]["pid"], record["group"]
    if not all(type(value) is int and value > 0 for value in (pid, group)):
        return False
    if process_is_alive(pid) or group_is_alive(group):
        return False
    allowed = {MARKER, LEASE, TRACE_NAME, "target"}
    return all(item.name in allowed and not item.is_symlink() for item in directory.iterdir())


def recover_one(directory, open_output, evidence):
    marker = directory / MARKER
    if directory.is_symlink() or marker.is_symlink() or not marker.is_file():
        return None
    record = json.loads(marker.read_text())
    if not eligible(directory, record):
        return None
    descriptor = acquire_lease(directory / LEASE, False)
    if descriptor is None:
        return None
    try:
        check_lease(descriptor, record["owner"])
        if not eligible(directory, record) or json.loads(marker.read_text()) != record:
            return None
        target = directory / "target"
        if open_output(target):
            return None
        size = allocated_bytes(target)
        trace = directory / TRACE_NAME
        if trace.exists():
            # 元の管理プロセスが終了結果を保存できなかった場合にも実行記録を救出する。
            with (evidence / f"{directory.name}.recovered.jsonl").open("xb") as stream:
                stream.write(trace.read_bytes())
        remove_owned(directory, tuple(record["identity"]))
        return {"target": str(target), "reclaimed_bytes": size}
    finally:
        os.close(descriptor)


def recover(root: Path, open_output, evidence: Path) -> list:
    recovered = []
    protected = [Path(name).resolve() for name in protected_outputs(os.environ)]
    for directory in root.glob(PREFIX + "*"):
        if any(directory.is_relative_to(path) or path.is_relative_to(directory) for path in protected):
            continue
        try:
            result = recover_one(directory, open_output, evidence)
            if result:
                recovered.append(result)
        except FileNotFoundError:
            # 別の回収処理が先に終わった場合も、存在しないファイルは再作成しない。
            continue
        except (KeyError, OSError, RuntimeError, TypeError, ValueError, subprocess.SubprocessError) as error:
            print(f"KDV retained {directory}: {error}", file=sys.stderr)
    return recovered
