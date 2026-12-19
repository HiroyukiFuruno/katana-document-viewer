"""Required acceptance source tracking and Git ownership checks."""
from __future__ import annotations

import os
import pathlib
import subprocess

try:
    from scripts.release.dod_config_core import ROOT
    from scripts.release.dod_config_paths import *
except ModuleNotFoundError:
    from dod_config_core import ROOT
    from dod_config_paths import *

def _path_label(path: pathlib.Path) -> str:
    try:
        return str(path.relative_to(ROOT))
    except ValueError:
        return str(path)

def missing_acceptance_source_code_files() -> list[str]:
    return missing_acceptance_source_code_files_from_paths(
        required_acceptance_source_integrity_paths()
    )


def missing_acceptance_source_code_files_from_paths(
    paths: tuple[pathlib.Path, ...]
) -> list[str]:
    return [
        _path_label(path)
        for path in paths
        if not path.is_file() or path.stat().st_size == 0
    ]


def untracked_acceptance_source_code_files() -> list[str]:
    return untracked_acceptance_source_code_files_from_paths(
        tuple(
            path
            for path in required_acceptance_source_integrity_paths()
            if path.is_file() and path.stat().st_size > 0
        )
    )


def untracked_acceptance_source_code_files_from_paths(
    paths: tuple[pathlib.Path, ...]
) -> list[str]:
    paths_by_repo: dict[pathlib.Path, list[pathlib.Path]] = {}
    untracked: list[str] = []
    for path in paths:
        repo_root = source_code_repo_root(path)
        if repo_root is None:
            untracked.append(_path_label(path))
            continue
        paths_by_repo.setdefault(repo_root, []).append(path)

    tracked_labels: set[str] = set()
    for repo_root, repo_paths in paths_by_repo.items():
        tracked_labels.update(git_tracked_source_file_labels(repo_root, tuple(repo_paths)))

    for path in paths:
        label = _path_label(path)
        if label not in tracked_labels and label not in untracked:
            untracked.append(label)
    return untracked


def required_acceptance_source_integrity_paths() -> tuple[pathlib.Path, ...]:
    return (
        REQUIRED_ACCEPTANCE_SOURCE_CODE_PATHS
        + required_acceptance_source_root_file_paths()
        + REQUIRED_ACCEPTANCE_REFERENCE_ARTIFACT_SOURCE_PATHS
    )


def required_acceptance_source_root_file_paths() -> tuple[pathlib.Path, ...]:
    paths: list[pathlib.Path] = []
    for root in REQUIRED_ACCEPTANCE_SOURCE_CODE_ROOTS:
        if not root.is_dir():
            continue
        paths.extend(path for path in root.rglob("*.rs") if path.is_file())
    return tuple(sorted(set(paths)))


def git_tracks_source_file(path: pathlib.Path) -> bool:
    repo_root = source_code_repo_root(path)
    if repo_root is None:
        return False
    relative = path.relative_to(repo_root)
    result = subprocess.run(
        ["git", "-C", str(repo_root), "ls-files", "--error-unmatch", str(relative)],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        check=False,
    )
    return result.returncode == 0


def git_tracked_source_file_labels(
    repo_root: pathlib.Path, paths: tuple[pathlib.Path, ...]
) -> tuple[str, ...]:
    relative_paths = {path.relative_to(repo_root).as_posix() for path in paths}
    if not relative_paths:
        return ()
    # Windows のコマンド長上限を超えないよう、照合は取得後に行う。
    result = subprocess.run(
        ["git", "-C", str(repo_root), "ls-files", "-z"],
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
        check=False,
    )
    if result.returncode != 0:
        return ()
    tracked: list[str] = []
    for raw_path in result.stdout.split(b"\0"):
        relative = os.fsdecode(raw_path)
        if relative in relative_paths:
            tracked.append(_path_label(repo_root / relative))
    return tuple(tracked)


def source_code_repo_root(path: pathlib.Path) -> pathlib.Path | None:
    try:
        path.relative_to(ROOT)
    except ValueError:
        return None
    return ROOT


def untracked_acceptance_source_code_files_from_labels(
    required_labels: tuple[str, ...], tracked_labels: tuple[str, ...]
) -> list[str]:
    tracked = set(tracked_labels)
    return [label for label in required_labels if label not in tracked]
