from __future__ import annotations
import json
import subprocess
from dataclasses import dataclass
from pathlib import Path


@dataclass(frozen=True)
class Worktree:
    path: Path
    branch: str | None
    bare: bool


def run(command: list[str], *, cwd: Path | None = None) -> str:
    completed = subprocess.run(
        command,
        check=False,
        cwd=cwd,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
    )
    if completed.returncode != 0:
        raise RuntimeError(f"{' '.join(command)} failed:\n{completed.stdout}")
    return completed.stdout


def release_errors(payload: dict[str, object] | None, version: str) -> list[str]:
    if payload is None:
        return [f"GitHub Release {version} does not exist."]
    if payload.get("isDraft") is True:
        return [f"GitHub Release {version} is still a draft."]
    if payload.get("isPrerelease") is True:
        return [f"GitHub Release {version} is a prerelease."]
    return []


def published_release(repository: str, version: str) -> list[str]:
    completed = subprocess.run(
        ["gh", "release", "view", version, "--repo", repository, "--json", "isDraft,isPrerelease"],
        check=False,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
    )
    if completed.returncode != 0:
        return release_errors(None, version)
    try:
        payload = json.loads(completed.stdout)
    except json.JSONDecodeError:
        return [f"GitHub Release {version} returned invalid JSON."]
    if not isinstance(payload, dict):
        return [f"GitHub Release {version} returned an invalid response."]
    return release_errors(payload, version)


def default_branch(repository: str) -> str:
    payload = json.loads(run(["gh", "repo", "view", repository, "--json", "defaultBranchRef"]))
    branch = payload.get("defaultBranchRef") if isinstance(payload, dict) else None
    if not isinstance(branch, dict) or not isinstance(branch.get("name"), str) or not branch["name"]:
        raise ValueError("GitHub repository did not return a default branch")
    return branch["name"]


def worktrees() -> list[Worktree]:
    entries: list[Worktree] = []
    current_path: Path | None = None
    current_branch: str | None = None
    current_bare = False
    for line in run(["git", "worktree", "list", "--porcelain"]).splitlines() + [""]:
        if not line:
            if current_path is not None:
                entries.append(Worktree(current_path, current_branch, current_bare))
            current_path = None
            current_branch = None
            current_bare = False
            continue
        key, _, value = line.partition(" ")
        if key == "worktree":
            current_path = Path(value)
        elif key == "branch":
            current_branch = value.removeprefix("refs/heads/")
        elif key == "bare":
            current_bare = True
    return entries


def is_merged(branch: str, default: str, *, cwd: Path | None = None) -> bool:
    # squash/rebase mergeでは祖先関係が変わるため、公開branchの最終treeも照合する。
    return is_ancestor(branch, default, cwd=cwd) or same_tree(branch, default, cwd=cwd)


def is_ancestor(branch: str, default: str, *, cwd: Path | None = None) -> bool:
    return subprocess.run(
        ["git", "merge-base", "--is-ancestor", branch, f"origin/{default}"],
        check=False,
        cwd=cwd,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    ).returncode == 0


def same_tree(branch: str, default: str, *, cwd: Path | None = None) -> bool:
    return subprocess.run(
        ["git", "diff", "--quiet", branch, f"origin/{default}", "--"],
        check=False,
        cwd=cwd,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    ).returncode == 0


def dirty(path: Path) -> bool:
    return bool(run(["git", "status", "--porcelain"], cwd=path).strip())


def retain_reasons(
    *,
    branch: str,
    default: str,
    merged: bool,
    checked_out: bool,
    is_dirty: bool,
) -> list[str]:
    reasons: list[str] = []
    if branch == default:
        reasons.append("default branch")
    if not merged:
        reasons.append("not merged into refreshed default branch")
    if checked_out:
        reasons.append("checked out by a worktree")
    if is_dirty:
        reasons.append("worktree has uncommitted changes")
    return reasons
