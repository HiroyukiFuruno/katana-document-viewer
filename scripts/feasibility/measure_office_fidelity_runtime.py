from __future__ import annotations
import shutil
import subprocess
from pathlib import Path


class FidelityError(RuntimeError):
    """A pinned reference, source artifact, or candidate surface was invalid."""


def require_tool(command: str) -> str:
    resolved = shutil.which(command)
    if resolved is None:
        raise FidelityError(f"required tool is unavailable: {command}")
    return resolved


def run(
    command: list[str],
    *,
    cwd: Path | None = None,
    env: dict[str, str] | None = None,
    accepted_codes: tuple[int, ...] = (0,),
) -> str:
    completed = subprocess.run(
        command,
        cwd=cwd,
        env=env,
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        check=False,
    )
    output = "\n".join(part for part in (completed.stdout, completed.stderr) if part).strip()
    if completed.returncode not in accepted_codes:
        rendered = " ".join(command)
        raise FidelityError(
            f"command failed ({completed.returncode}): {rendered}\n{output}"
        )
    return output
