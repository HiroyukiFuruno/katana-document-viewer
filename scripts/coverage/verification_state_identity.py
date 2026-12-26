from __future__ import annotations
import hashlib
import json
import os
import subprocess
import tempfile
from contextlib import contextmanager
from datetime import datetime, timezone
from pathlib import Path
from typing import Iterator
from verification_state_common import EXCLUDED_PREFIXES, SCHEMA_VERSION


def utc_now() -> str:
    return datetime.now(timezone.utc).replace(microsecond=0).isoformat().replace("+00:00", "Z")


def git_output(repo: Path, *command: str) -> str:
    return subprocess.run(
        ["git", *command], cwd=repo, check=True, capture_output=True, text=True, encoding="utf-8"
    ).stdout


def relevant_path(relative: str, receipt: Path, repo: Path) -> bool:
    if relative == receipt.relative_to(repo).as_posix():
        return False
    return not relative.startswith(EXCLUDED_PREFIXES)


def input_digest(repo: Path, receipt: Path) -> str:
    """Hash tracked and untracked source inputs while excluding generated outputs."""
    files = git_output(repo, "ls-files", "--cached", "--others", "--exclude-standard", "-z").split("\0")
    digest = hashlib.sha256()
    for relative in sorted(path for path in files if path and relevant_path(path, receipt, repo)):
        path = repo / relative
        if not path.is_file():
            continue
        digest.update(relative.encode("utf-8"))
        digest.update(b"\0")
        digest.update(path.read_bytes())
        digest.update(b"\0")
    return digest.hexdigest()


def head(repo: Path) -> str:
    return git_output(repo, "rev-parse", "HEAD").strip()


def new_receipt(repo: Path, receipt: Path, previous: dict[str, object] | None = None) -> dict[str, object]:
    return {
        "schema_version": SCHEMA_VERSION,
        "repository": str(repo),
        "head": head(repo),
        "input_digest": input_digest(repo, receipt),
        "stages": {},
        "coverage_failures": list(previous.get("coverage_failures", [])) if previous else [],
        "focuses": {},
    }


def load_receipt(repo: Path, receipt: Path) -> dict[str, object]:
    if not receipt.exists():
        return new_receipt(repo, receipt)
    try:
        value = json.loads(receipt.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise ValueError(f"invalid verification receipt: {error}") from error
    if not isinstance(value, dict) or value.get("schema_version") != SCHEMA_VERSION:
        raise ValueError("unsupported verification receipt schema")
    if not isinstance(value.get("stages"), dict):
        raise ValueError("verification receipt stages are invalid")
    if not isinstance(value.get("coverage_failures", []), list):
        raise ValueError("verification receipt coverage failure history is invalid")
    if not isinstance(value.get("focuses", {}), dict):
        raise ValueError("verification receipt focused coverage history is invalid")
    return value


def write_receipt(receipt: Path, value: dict[str, object]) -> None:
    receipt.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile("w", encoding="utf-8", dir=receipt.parent, delete=False) as output:
        json.dump(value, output, indent=2, sort_keys=True)
        output.write("\n")
        temporary = Path(output.name)
    os.replace(temporary, receipt)


@contextmanager
def receipt_lock(receipt: Path) -> Iterator[None]:
    lock = receipt.with_name(f"{receipt.name}.lock")
    lock.parent.mkdir(parents=True, exist_ok=True)
    descriptor = os.open(lock, os.O_CREAT | os.O_RDWR)
    acquired = False
    try:
        if os.name == "posix":
            import fcntl

            try:
                fcntl.flock(descriptor, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError as error:
                raise ValueError(f"verification receipt is already in use: {lock}") from error
        elif os.name == "nt":
            import msvcrt

            if os.fstat(descriptor).st_size == 0:
                os.write(descriptor, b"0")
            os.lseek(descriptor, 0, os.SEEK_SET)
            try:
                msvcrt.locking(descriptor, msvcrt.LK_NBLCK, 1)
            except OSError as error:
                raise ValueError(f"verification receipt is already in use: {lock}") from error
        else:
            raise ValueError(f"unsupported receipt lock platform: {os.name}")
        acquired = True
        os.ftruncate(descriptor, 0)
        os.write(descriptor, str(os.getpid()).encode("ascii"))
        yield
    finally:
        if acquired:
            if os.name == "posix":
                import fcntl

                fcntl.flock(descriptor, fcntl.LOCK_UN)
            elif os.name == "nt":
                import msvcrt

                os.lseek(descriptor, 0, os.SEEK_SET)
                msvcrt.locking(descriptor, msvcrt.LK_UNLCK, 1)
        os.close(descriptor)


def current_identity(repo: Path, receipt: Path) -> tuple[str, str]:
    return head(repo), input_digest(repo, receipt)
