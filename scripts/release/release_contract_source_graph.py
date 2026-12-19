"""Resolve local release-contract imports without executing the contract."""
from __future__ import annotations

import argparse
import ast
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ENTRYPOINT = "scripts/release/verify-release-contract.py"


def canonical_paths(root: Path = ROOT) -> list[str]:
    root = root.resolve()
    pending = [ENTRYPOINT]
    loaded: set[str] = set()
    while pending:
        relative = pending.pop()
        if relative in loaded:
            continue
        tree = parse(root, relative)
        loaded.add(relative)
        pending.extend(local_imports(tree, relative, root))
    return sorted(path for path in loaded if Path(path).name.startswith("release_contract_"))


def parse(root: Path, relative: str) -> ast.Module:
    path = (root / relative).resolve()
    try:
        path.relative_to(root)
    except ValueError as error:
        raise ValueError(f"release contract source escapes repository: {relative}") from error
    try:
        return ast.parse(path.read_text(encoding="utf-8"), filename=str(path))
    except OSError as error:
        raise ValueError(f"release contract source is unreadable: {relative}: {error}") from error


def local_imports(tree: ast.Module, relative: str, root: Path) -> list[str]:
    found: list[str] = []
    seen: set[int] = set()
    walk(tree.body, relative, root, found, seen, conditional=False)
    all_local = {
        id(node) for node in ast.walk(tree)
        if isinstance(node, (ast.Import, ast.ImportFrom)) and import_names(node)
    }
    if all_local != seen:
        raise ValueError(f"unsupported release contract import syntax: {relative}")
    for node in ast.walk(tree):
        if isinstance(node, ast.Call) and (
            isinstance(node.func, ast.Name) and node.func.id == "__import__"
            or isinstance(node.func, ast.Attribute) and node.func.attr == "import_module"
        ):
            raise ValueError(f"dynamic import is unsupported: {relative}")
    return found


def walk(nodes, relative: str, root: Path, found: list[str], seen: set[int], conditional: bool) -> None:
    for node in nodes:
        names = import_names(node)
        if names:
            seen.add(id(node))
        if names and conditional:
            raise ValueError(f"conditional release contract import is unsupported: {relative}")
        for name in names:
            found.append(local_path(root, name))
        if isinstance(node, ast.Try):
            branches = [set(direct_imports(part)) for part in [node.body, *(item.body for item in node.handlers)]]
            if len(branches) > 1 and any(branches) and any(value != branches[0] for value in branches[1:]):
                raise ValueError(f"try fallback release contract imports differ: {relative}")
            walk(node.body, relative, root, found, seen, conditional)
            for handler in node.handlers:
                walk(handler.body, relative, root, found, seen, conditional)
            walk(node.orelse, relative, root, found, seen, conditional)
            walk(node.finalbody, relative, root, found, seen, conditional)
        elif isinstance(node, (ast.If, ast.For, ast.AsyncFor, ast.While, ast.With, ast.AsyncWith)):
            walk(node.body, relative, root, found, seen, True)
            walk(getattr(node, "orelse", []), relative, root, found, seen, True)


def direct_imports(nodes) -> list[str]:
    return [name for node in nodes for name in import_names(node)]


def import_names(node: ast.stmt) -> list[str]:
    if isinstance(node, ast.ImportFrom):
        module = node.module or ""
        if module == "scripts.release":
            return [item.name for item in node.names if valid_name(item.name)]
        if module.startswith("scripts.release."):
            return local_module(module.removeprefix("scripts.release."))
        if node.level == 0:
            return local_module(module)
    if isinstance(node, ast.Import):
        return [name.name.removeprefix("scripts.release.") for name in node.names if valid_name(name.name.removeprefix("scripts.release."))]
    return []


def local_module(name: str) -> list[str]:
    return [name] if valid_name(name) else []


def valid_name(name: str) -> bool:
    return name.startswith("release_contract_") and "." not in name and name.isidentifier()


def local_path(root: Path, name: str) -> str:
    relative = f"scripts/release/{name}.py"
    path = (root / relative).resolve()
    try:
        path.relative_to(root)
    except ValueError as error:
        raise ValueError(f"release contract source escapes repository: {relative}") from error
    if not path.is_file():
        raise ValueError(f"release contract local import is missing: {relative}")
    return relative


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=ROOT)
    args = parser.parse_args()
    print(json.dumps(canonical_paths(args.root), ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
