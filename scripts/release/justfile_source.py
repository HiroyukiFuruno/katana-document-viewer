"""Read a Justfile with local ``import`` directives expanded in source order."""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path


IMPORT = re.compile(r"^\s*import\s+['\"](?P<path>[^'\"]+)['\"]\s*$")
UNSUPPORTED_DIRECTIVE = re.compile(r"^\s*(?:import\?(?=\s|['\"])|mod\b)")


def effective_justfile_text(path: Path) -> str:
    """Return ``path`` after recursively replacing local imports with their source."""
    text, _ = _expand(path.resolve(), (), path.resolve().parent)
    return text


def effective_justfile_sources(path: Path) -> tuple[Path, ...]:
    """Return every source used by ``path`` in first-use order."""
    root = path.resolve().parent
    _, sources = _expand(path.resolve(), (), root)
    return tuple(dict.fromkeys(sources))


def _expand(path: Path, ancestry: tuple[Path, ...], root: Path) -> tuple[str, list[Path]]:
    if path in ancestry:
        cycle = " -> ".join(str(item) for item in (*ancestry, path))
        raise ValueError(f"Justfile import cycle: {cycle}")
    if not path.is_file():
        raise ValueError(f"Justfile import is missing: {path}")
    lines: list[str] = []
    sources = [path]
    for line in path.read_text(encoding="utf-8").splitlines(keepends=True):
        match = IMPORT.fullmatch(line.rstrip("\r\n"))
        if match is None:
            if UNSUPPORTED_DIRECTIVE.match(line):
                raise ValueError(f"unsupported Justfile import directive: {line.strip()}")
            lines.append(line)
            continue
        imported = (path.parent / match.group("path")).resolve()
        try:
            imported.relative_to(root)
        except ValueError as error:
            raise ValueError(f"Justfile import escapes repository: {imported}") from error
        imported_text, imported_sources = _expand(imported, (*ancestry, path), root)
        lines.append(imported_text)
        sources.extend(imported_sources)
    return "".join(lines), sources


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("justfile", type=Path)
    args = parser.parse_args(argv)
    sys.stdout.buffer.write(effective_justfile_text(args.justfile).encode("utf-8"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
