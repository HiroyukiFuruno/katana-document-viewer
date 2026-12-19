"""Read the document-boundary shell sources without executing them."""
from __future__ import annotations

import re
from pathlib import Path


ENTRYPOINT = "scripts/document-surface-boundary-check.sh"
_SOURCE = re.compile(r'^source\s+"\$script_dir/([A-Za-z0-9][A-Za-z0-9_-]*\.sh)"\s*$')
_ANY_SOURCE = re.compile(r"^(?:source|\.)\b")
_HEREDOC = re.compile(r"<<-?\s*['\"]?([A-Za-z_][A-Za-z0-9_]*)")


def source_text(root: Path) -> str:
    """Return the entrypoint and every statically sourced local shell file."""
    root = root.resolve()
    pending = [ENTRYPOINT]
    loaded: list[str] = []
    while pending:
        relative = pending.pop(0)
        if relative in loaded:
            continue
        text = read_source(root, relative)
        loaded.append(relative)
        pending.extend(imports(relative, text))
    return "\n".join(read_source(root, relative) for relative in loaded)


def read_source(root: Path, relative: str) -> str:
    path = (root / relative).resolve()
    try:
        path.relative_to(root)
    except ValueError as error:
        raise ValueError(f"document boundary source escapes repository: {relative}") from error
    if not path.is_file():
        raise ValueError(f"document boundary source is missing: {relative}")
    return path.read_text(encoding="utf-8")


def imports(relative: str, text: str) -> list[str]:
    found: list[str] = []
    heredoc_end: str | None = None
    for line in text.splitlines():
        if heredoc_end is not None:
            if line.strip() == heredoc_end:
                heredoc_end = None
            continue
        stripped = line.strip()
        if not stripped or stripped.startswith("#"):
            continue
        match = _SOURCE.fullmatch(stripped)
        if match:
            found.append(f"scripts/{match.group(1)}")
        elif _ANY_SOURCE.match(stripped):
            raise ValueError(f"unsupported document boundary source syntax: {relative}")
        marker = _HEREDOC.search(stripped)
        if marker is not None:
            heredoc_end = marker.group(1)
    if heredoc_end is not None:
        raise ValueError(f"unterminated document boundary heredoc: {relative}")
    return found
