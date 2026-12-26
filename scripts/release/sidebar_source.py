"""Identify the source and reject captures spanning two fixture revisions."""
import os
import subprocess


def source_identifier() -> str:
    explicit = os.environ.get("GITHUB_SHA")
    if explicit:
        return explicit
    try:
        revision = subprocess.run(
            ["git", "rev-parse", "HEAD"],
            check=True,
            capture_output=True,
            text=True,
        ).stdout.strip()
        dirty = subprocess.run(
            ["git", "status", "--porcelain", "--untracked-files=normal"],
            check=True,
            capture_output=True,
            text=True,
        ).stdout.strip()
    except (OSError, subprocess.SubprocessError):
        return "unavailable"
    return f"git:{revision}:{'dirty' if dirty else 'clean'}"


def changed_inputs(start: dict, end: dict) -> list[str]:
    before = {item["path"]: item for item in start.get("inputs", [])}
    after = {item["path"]: item for item in end.get("inputs", [])}
    fields = ("inode", "size", "mtime_ns", "ctime_ns", "sha256")
    changed = []
    for path in sorted(before.keys() | after.keys()):
        old, new = before.get(path, {}), after.get(path, {})
        if (not old.get("sha256") or not new.get("sha256")
                or any(old.get(key) != new.get(key) for key in fields)):
            changed.append(path)
    return changed
