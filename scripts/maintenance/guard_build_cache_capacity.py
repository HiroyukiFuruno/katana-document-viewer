from __future__ import annotations
import os
from pathlib import Path


def target_size(target: Path, seen: set[tuple[int, int]]) -> int:
    if not target.exists():
        return 0
    size = 0
    def raise_error(error: OSError) -> None:
        raise error

    for directory, _, files in os.walk(target, onerror=raise_error):
        for name in files:
            path = Path(directory) / name
            try:
                if not path.is_symlink():
                    stat = path.stat()
                    identity = (stat.st_dev, stat.st_ino)
                    if stat.st_ino == 0 or identity not in seen:
                        size += stat.st_size
                        if stat.st_ino != 0:
                            seen.add(identity)
            except FileNotFoundError:
                continue
    return size
