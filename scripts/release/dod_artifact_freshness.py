"""Artifact freshness collection and source-dirty checks."""
from __future__ import annotations

import os
import pathlib
import subprocess

try:
    from scripts.release.dod_artifact_manifest import path_label, required_acceptance_file_paths, required_acceptance_freshness_paths
    from scripts.release.dod_config_core import ROOT
    from scripts.release.dod_freshness_primitives import *
    from scripts.release.dod_source_tracking import *
except ModuleNotFoundError:
    from dod_artifact_manifest import path_label, required_acceptance_file_paths, required_acceptance_freshness_paths
    from dod_config_core import ROOT
    from dod_freshness_primitives import *
    from dod_source_tracking import *


def acceptance_artifact_source_freshness_errors() -> list[str]:
    artifact_mtimes = {
        path_label(path): path.stat().st_mtime
        for path in required_acceptance_file_paths()
        if path.is_file() and path.stat().st_size > 0
    }
    dirty = dirty_source_paths(ROOT)
    source_mtimes = {
        path_label(path): path.stat().st_mtime
        for path in required_acceptance_source_integrity_paths()
        if path.is_file() and path.stat().st_size > 0
        and acceptance_source_path_requires_fresh_artifact(path, dirty)
    }
    return acceptance_artifact_source_freshness_errors_from_mtimes(
        artifact_mtimes=artifact_mtimes, source_mtimes=source_mtimes
    )


def dirty_source_paths(repo: pathlib.Path) -> set[pathlib.Path] | None:
    # 変更前後を別々のパスとして取得し、改行を含む名前も区別する。
    result = subprocess.run(
        ["git", "status", "--porcelain=v1", "-z", "--no-renames", "--untracked-files=all"],
        cwd=repo, check=False, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
    )
    if result.returncode != 0:
        return None
    entries = result.stdout.split(b"\0")
    if entries.pop() or any(len(item) < 4 or item[2:3] != b" " for item in entries):
        return None
    return {repo / os.fsdecode(item[3:]) for item in entries}


def acceptance_source_path_requires_fresh_artifact(
    path: pathlib.Path, dirty: set[pathlib.Path] | None
) -> bool:
    if dirty is None or path in dirty:
        return True
    resolved = path.resolve()
    return not resolved.is_relative_to(ROOT) or resolved in dirty


def acceptance_artifact_freshness_errors(confirmed_at: str) -> list[str]:
    path_mtimes = {
        path_label(path): path.stat().st_mtime
        for path in required_acceptance_freshness_paths()
        if path.is_file() and path.stat().st_size > 0
    }
    return acceptance_artifact_freshness_errors_from_mtimes(confirmed_at, path_mtimes)
