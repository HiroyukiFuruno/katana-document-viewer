"""Parse the release DoD's local module graph without executing it."""
from __future__ import annotations

import argparse
import ast
import json
from pathlib import Path, PureWindowsPath

ROOT = Path(__file__).resolve().parents[2]
ENTRYPOINT = "scripts/release/assert-viewer-recovery-dod.py"
CONFIG = "scripts/release/dod_config_core.py"
MANIFESTS = {"DOD_CONFIGURATION_SOURCES", "DOD_SUPPORT_MODULE_SOURCES"}


def canonical_paths(root: Path = ROOT) -> list[str]:
    root = root.resolve()
    registered = registered_paths(root)
    reachable = reachable_paths(root)
    if reachable != registered:
        missing, extra = sorted(reachable - registered), sorted(registered - reachable)
        raise ValueError(f"DoD module manifest mismatch: missing={missing}, unreachable={extra}")
    return sorted(reachable)


def registered_paths(root: Path) -> set[str]:
    tree = parse(root, CONFIG)
    values: list[str] = []
    counts = {name: 0 for name in MANIFESTS}
    for node in tree.body:
        if not isinstance(node, ast.Assign):
            continue
        names = [target.id for target in node.targets if isinstance(target, ast.Name) and target.id in MANIFESTS]
        for name in names:
            counts[name] += 1
        if names:
            values.extend(tuple_paths(node.value, root))
    if any(count != 1 for count in counts.values()):
        raise ValueError("each DoD source manifest must be defined exactly once")
    if len(values) != len(set(values)):
        raise ValueError("DoD source manifests contain duplicate paths")
    return set(values)


def tuple_paths(value: ast.expr, root: Path) -> list[str]:
    if not isinstance(value, (ast.Tuple, ast.List)):
        raise ValueError("DoD source manifest must be a literal tuple")
    return [manifest_path(item, root) for item in value.elts]


def manifest_path(value: ast.expr, root: Path) -> str:
    if not (
        isinstance(value, ast.BinOp)
        and isinstance(value.op, ast.Div)
        and isinstance(value.left, ast.Name)
        and value.left.id == "ROOT"
        and isinstance(value.right, ast.Constant)
        and isinstance(value.right.value, str)
    ):
        raise ValueError("DoD source manifest path must be ROOT / string")
    raw = value.right.value
    if (
        Path(raw).is_absolute()
        or PureWindowsPath(raw).is_absolute()
        or "\\" in raw
        or any(part in {"", ".", ".."} for part in raw.split("/"))
    ):
        raise ValueError(f"DoD source manifest path is non-normal: {raw}")
    path = (root / raw).resolve()
    try:
        relative = path.relative_to(root).as_posix()
    except ValueError as error:
        raise ValueError(f"DoD source manifest path escapes repository: {value.right.value}") from error
    if not path.is_file():
        raise ValueError(f"DoD source manifest file is missing: {relative}")
    if not path.name.startswith("dod_"):
        raise ValueError(f"DoD source manifest must contain dod_ module: {relative}")
    return relative


def reachable_paths(root: Path) -> set[str]:
    pending = [ENTRYPOINT]
    loaded: set[str] = set()
    while pending:
        relative = pending.pop()
        if relative in loaded:
            continue
        tree = parse(root, relative)
        loaded.add(relative)
        pending.extend(local_imports(tree, relative, root))
    return {item for item in loaded if Path(item).name.startswith("dod_")}


def parse(root: Path, relative: str) -> ast.Module:
    path = (root / relative).resolve()
    try:
        path.relative_to(root.resolve())
    except ValueError as error:
        raise ValueError(f"DoD module path escapes repository: {relative}") from error
    try:
        return ast.parse(path.read_text(encoding="utf-8"), filename=str(path))
    except OSError as error:
        raise ValueError(f"DoD source module is unreadable: {relative}: {error}") from error


def local_imports(tree: ast.Module, relative: str, root: Path) -> list[str]:
    found: list[str] = []
    seen: set[int] = set()
    walk_statements(tree.body, relative, root, found, seen, conditional=False)
    all_local = {
        id(node) for node in ast.walk(tree)
        if isinstance(node, (ast.Import, ast.ImportFrom)) and import_modules(node)
    }
    if all_local != seen:
        raise ValueError(f"unsupported local DoD import syntax: {relative}")
    for node in ast.walk(tree):
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)) and any(
            import_modules(child) for child in ast.walk(node) if isinstance(child, (ast.Import, ast.ImportFrom))
        ):
            raise ValueError(f"deferred local DoD import is unsupported: {relative}")
        if isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute) and node.func.attr == "import_module":
            raise ValueError(f"dynamic import is unsupported: {relative}")
        if isinstance(node, ast.Call) and isinstance(node.func, ast.Name) and node.func.id == "__import__":
            raise ValueError(f"dynamic import is unsupported: {relative}")
    return found


def walk_statements(nodes, relative: str, root: Path, found: list[str], seen: set[int], conditional: bool) -> None:
    for node in nodes:
        names = import_modules(node)
        if names:
            seen.add(id(node))
        if names and conditional:
            raise ValueError(f"conditional local DoD import is unsupported: {relative}")
        for name in names:
            path = f"scripts/release/{name}.py"
            if not (root / path).is_file():
                raise ValueError(f"local DoD import is missing: {path}")
            found.append(path)
        if isinstance(node, ast.Try):
            branch_sets = [set(direct_imports(branch)) for branch in [node.body, *(handler.body for handler in node.handlers)]]
            if len(branch_sets) > 1 and any(branch_sets) and any(items != branch_sets[0] for items in branch_sets[1:]):
                raise ValueError(f"try fallback local DoD imports differ: {relative}")
            walk_statements(node.body, relative, root, found, seen, conditional)
            for handler in node.handlers:
                walk_statements(handler.body, relative, root, found, seen, conditional)
            walk_statements(node.orelse, relative, root, found, seen, conditional)
            walk_statements(node.finalbody, relative, root, found, seen, conditional)
        elif isinstance(node, (ast.If, ast.For, ast.AsyncFor, ast.While)):
            walk_statements(node.body, relative, root, found, seen, True)
            walk_statements(node.orelse, relative, root, found, seen, True)
        elif isinstance(node, (ast.With, ast.AsyncWith)):
            walk_statements(node.body, relative, root, found, seen, True)


def direct_imports(nodes) -> list[str]:
    return [name for node in nodes for name in import_modules(node)]


def import_modules(node: ast.stmt) -> list[str]:
    if isinstance(node, ast.ImportFrom):
        module = node.module or ""
        if module.startswith("scripts.release.dod_"):
            return [module.rsplit(".", 1)[-1]]
        if node.level == 0 and module.startswith("dod_"):
            return [module.split(".", 1)[0]]
        if module == "scripts.release":
            return [name.name for name in node.names if name.name.startswith("dod_")]
    if isinstance(node, ast.Import):
        return [name.name.rsplit(".", 1)[-1] for name in node.names if name.name.startswith("scripts.release.dod_")]
    return []


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=ROOT)
    args = parser.parse_args()
    print(json.dumps(canonical_paths(args.root), ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
