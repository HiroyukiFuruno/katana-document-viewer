from __future__ import annotations
import fnmatch
import json
import posixpath
import re
import subprocess
import tomllib
from pathlib import Path
from typing import Iterable
from verify_issue_governance_common import DEPENDENCY_FILES, ZERO_SHA


def run(command: list[str], *, input_text: str | None = None) -> str:
    completed = subprocess.run(
        command,
        check=False,
        input=input_text,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
    )
    if completed.returncode != 0:
        raise RuntimeError(f"{' '.join(command)} failed:\n{completed.stdout}")
    return completed.stdout


def repository_from_origin(origin: str) -> str:
    value = origin.strip()
    if value.endswith(".git"):
        value = value[:-4]
    for prefix in ("https://github.com/", "git@github.com:"):
        if value.startswith(prefix):
            repository = value.removeprefix(prefix)
            if re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", repository):
                return repository
    raise ValueError("origin must be a GitHub owner/repository URL")


def default_branch() -> str:
    try:
        reference = run(["git", "symbolic-ref", "--short", "refs/remotes/origin/HEAD"]).strip()
        return reference.removeprefix("origin/")
    except RuntimeError:
        payload = json.loads(run(["gh", "repo", "view", "--json", "defaultBranchRef"]))
        branch = payload.get("defaultBranchRef")
        if not isinstance(branch, dict) or not isinstance(branch.get("name"), str):
            raise ValueError("unable to determine the repository default branch")
        return branch["name"]


def changed_files(local_sha: str, remote_sha: str) -> set[str]:
    if remote_sha == ZERO_SHA:
        commits = run(["git", "rev-list", local_sha, "--not", "--remotes=origin"]).splitlines()
        return {
            line
            for commit in commits
            for line in run(
                ["git", "diff-tree", "--root", "--no-commit-id", "--name-only", "-r", "-m", commit]
            ).splitlines()
            if line
        }
    return {line for line in run(["git", "diff", "--name-only", f"{remote_sha}..{local_sha}"]).splitlines() if line}


def commit_text(local_sha: str, remote_sha: str, default: str = "master") -> str:
    if remote_sha == ZERO_SHA:
        return run(["git", "log", "--format=%B", local_sha, "--not", "--remotes=origin"])
    reference = f"refs/remotes/origin/{default}"
    try:
        run(["git", "rev-parse", "--verify", "--quiet", reference])
    except RuntimeError:
        run(["git", "fetch", "--no-tags", "origin", f"refs/heads/{default}:{reference}"])
    return run(["git", "log", "--format=%B", f"{remote_sha}..{local_sha}", "--not", reference])


def dependency_change(files: Iterable[str]) -> bool:
    return any(Path(path).name in DEPENDENCY_FILES for path in files)


def manifest_at_commit(local_sha: str, filename: str) -> str | None:
    if filename not in run(["git", "ls-tree", "-r", "--name-only", local_sha, "--", filename]).splitlines():
        return None
    return run(["git", "show", f"{local_sha}:{filename}"])


def has_source_override(value: object) -> bool:
    if isinstance(value, dict):
        return "path" in value or "git" in value or any(has_source_override(item) for item in value.values())
    if isinstance(value, list):
        return any(has_source_override(item) for item in value)
    return False


def dependency_sections(manifest: dict[str, object]) -> list[object]:
    names = ("dependencies", "dev-dependencies", "build-dependencies")
    sections = [manifest.get(name) for name in names]
    workspace = manifest.get("workspace")
    if isinstance(workspace, dict):
        sections.append(workspace.get("dependencies"))
    targets = manifest.get("target")
    if isinstance(targets, dict):
        sections.extend(target.get(name) for target in targets.values() if isinstance(target, dict) for name in names)
    sections.extend((manifest.get("patch"), manifest.get("replace")))
    return sections


def workspace_member_paths(local_sha: str) -> set[str]:
    content = manifest_at_commit(local_sha, "Cargo.toml")
    if content is None:
        return set()
    workspace = tomllib.loads(content).get("workspace")
    if not isinstance(workspace, dict) or not isinstance(workspace.get("members"), list):
        return set()
    excluded = workspace.get("exclude", [])
    if not isinstance(excluded, list) or any(
        not isinstance(path, str) or posixpath.isabs(path) for path in excluded
    ):
        return set()
    members: set[str] = set()
    for member in workspace["members"]:
        if not isinstance(member, str) or posixpath.isabs(member):
            continue
        normalized = posixpath.normpath(member)
        if (
            normalized != ".."
            and not normalized.startswith("../")
            and not any(fnmatch.fnmatchcase(normalized, posixpath.normpath(path)) for path in excluded)
        ):
            members.add(normalized)
    return members


def is_workspace_dependency(name: str, definition: object, filename: str, local_sha: str) -> bool:
    if not isinstance(definition, dict) or "git" in definition:
        return False
    path = definition.get("path")
    if not isinstance(path, str) or posixpath.isabs(path):
        return False
    if any(has_source_override(value) for key, value in definition.items() if key != "path"):
        return False
    destination = posixpath.normpath(posixpath.join(posixpath.dirname(filename), path))
    if destination not in workspace_member_paths(local_sha):
        return False
    content = manifest_at_commit(local_sha, posixpath.join(destination, "Cargo.toml"))
    if content is None:
        return False
    package = tomllib.loads(content).get("package")
    # 同commitの正式memberだけを接続し、同名の外部sourceを例外扱いしない。
    return isinstance(package, dict) and package.get("name") == definition.get("package", name)


def section_has_external_override(section: object, filename: str, local_sha: str) -> bool:
    if not isinstance(section, dict):
        return has_source_override(section)
    return any(
        has_source_override(definition)
        and not is_workspace_dependency(name, definition, filename, local_sha)
        for name, definition in section.items()
    )
