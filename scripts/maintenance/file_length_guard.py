#!/usr/bin/env python3
"""Guard tracked implementation files against the repository line limit."""

from __future__ import annotations

import argparse
import json
from pathlib import Path
import subprocess
import sys

from file_length_guard_git import diff_paths, git_paths, index_blobs, safe_paths, tracked

MAX_LINES = 200
LANGUAGES = {
    ".c": "c", ".cc": "cpp", ".cpp": "cpp", ".cxx": "cpp", ".go": "go",
    ".h": "c-header", ".hpp": "cpp-header", ".java": "java", ".js": "javascript",
    ".jsx": "javascript", ".mjs": "javascript", ".ps1": "powershell", ".py": "python",
    ".rb": "ruby", ".rs": "rust", ".sh": "shell", ".swift": "swift", ".ts": "typescript",
    ".tsx": "typescript",
}


def language(path: Path, data: bytes) -> str | None:
    if path.name == "lefthook.yml":
        return "hook-config"
    if path.name == "Justfile":
        return "justfile"
    if path.suffix.lower() == ".just":
        return "justfile"
    if ".github" in path.parts and "workflows" in path.parts and path.suffix.lower() in {".yml", ".yaml"}:
        return "github-actions"
    found = LANGUAGES.get(path.suffix.lower())
    if found:
        return found
    first = data.splitlines()[:1]
    if first and first[0].startswith(b"#!"):
        line = first[0].decode("utf-8", "ignore")
        if "python" in line:
            return "python"
        if "bash" in line or line.endswith("/sh"):
            return "shell"
    return None


def inspect_data(path: Path, data: bytes, source: str) -> dict:
    kind = language(path, data)
    result = {"path": str(path), "source": source}
    if kind is None:
        result.update(status="ignored", reason="tracked non-implementation path")
        return result
    if b"\0" in data:
        result.update(status="error", language=kind, reason="NUL byte in implementation file")
        return result
    try:
        text = data.decode("utf-8")
    except UnicodeDecodeError as error:
        result.update(status="error", language=kind, reason=f"non-UTF-8: {error}")
        return result
    lines = len(text.splitlines())
    result.update(language=kind, lines=lines)
    result["status"] = "violation" if lines > MAX_LINES else "ok"
    if lines > MAX_LINES:
        result["limit"] = MAX_LINES
    return result


def inspect(path: Path, source: str = "worktree") -> dict:
    try:
        return inspect_data(path, path.read_bytes(), source)
    except OSError as error:
        return {"path": str(path), "source": source, "status": "error", "reason": str(error)}


def changed(root: Path, base_ref: str) -> list[Path]:
    commands = (
        ["git", "diff", "--cached", "--name-status", "-z", "--diff-filter=ACMRD", base_ref, "--"],
        ["git", "diff", "--name-status", "-z", "--diff-filter=ACMRD", "--"],
        ["git", "diff", "--name-status", "-z", "--diff-filter=ACMRD", base_ref, "--"],
    )
    paths = [value for command in commands for value in diff_paths(root, command)]
    untracked = git_paths(root, ["git", "ls-files", "-z", "--others", "--exclude-standard"])
    return safe_paths(root, [root / value for value in paths] + untracked)


def selected(root: Path, scope: str, base_ref: str) -> list[Path]:
    if scope == "full":
        return safe_paths(root, tracked(root) + git_paths(root, ["git", "ls-files", "-z", "--others", "--exclude-standard"]))
    return changed(root, base_ref)


def run(root: Path, scope: str, base_ref: str = "HEAD") -> tuple[int, dict]:
    root = root.resolve()
    records = []
    paths = selected(root, scope, base_ref)
    index = index_blobs(root, paths) if scope == "changed" else {}
    for path in paths:
        if path.is_file():
            records.append(inspect(path))
        if scope == "changed":
            staged = index.get(path)
            if staged is not None:
                records.append(inspect_data(path, staged, "index"))
    violations = [item for item in records if item["status"] == "violation"]
    errors = [item for item in records if item["status"] == "error"]
    summary = {"scope": scope, "base_ref": base_ref, "limit": MAX_LINES, "files": records,
               "checked": sum(item["status"] in {"ok", "violation"} for item in records),
               "ignored": sum(item["status"] == "ignored" for item in records),
               "violations": len(violations), "errors": len(errors)}
    return (1 if violations or errors else 0), summary


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("--scope", choices=("changed", "full"), required=True)
    parser.add_argument("--base-ref", default="HEAD")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args(argv)
    try:
        code, result = run(args.root.resolve(), args.scope, args.base_ref)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print(f"file length guard: {error}", file=sys.stderr)
        return 2
    if args.json:
        print(json.dumps(result, ensure_ascii=False, sort_keys=True))
    else:
        print(f"file length guard: scope={result['scope']} checked={result['checked']} "
              f"ignored={result['ignored']} violations={result['violations']} errors={result['errors']}")
        for item in result["files"]:
            if item["status"] in {"violation", "error"}:
                print(f"{item['status']}: {item['path']}: {item.get('lines', item.get('reason'))}", file=sys.stderr)
    return code


if __name__ == "__main__":
    raise SystemExit(main())
