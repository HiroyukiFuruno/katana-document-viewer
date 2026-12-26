from __future__ import annotations
import os
import shutil
from pathlib import Path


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


def remove_owned(directory: Path, identity: tuple[int, int]) -> None:
    stat = directory.lstat()
    if directory.is_symlink() or (stat.st_dev, stat.st_ino) != identity:
        raise RuntimeError(f"owned output changed identity: {directory}")
    shutil.rmtree(directory)
