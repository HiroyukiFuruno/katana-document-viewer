#!/usr/bin/env python3
"""Audit or safely clean release branches only after a GitHub Release exists."""

from __future__ import annotations

import argparse
import contextlib
import io
import json
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path

from git_fixture_environment import isolated_git_fixture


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


def refresh_default(default: str, apply: bool) -> None:
    if not apply:
        print(f"audit: would switch to {default} and fast-forward from origin/{default}")
        return
    run(["git", "switch", default])
    run(["git", "pull", "--ff-only", "origin", default])


def local_cleanup(default: str, apply: bool) -> int:
    refresh_default(default, apply)
    if apply:
        fetch_remote_tracking(default)
    entries = [entry for entry in worktrees() if not entry.bare]
    current = Path.cwd().resolve()
    branch_worktrees = {entry.branch: entry for entry in entries if entry.branch is not None}
    failures = 0
    for entry in entries:
        if entry.path.resolve() == current or entry.branch is None or entry.branch == default:
            continue
        reasons = retain_reasons(
            branch=entry.branch,
            default=default,
            merged=is_merged(entry.branch, default),
            checked_out=True,
            is_dirty=dirty(entry.path),
        )
        unsafe_reasons = [reason for reason in reasons if reason != "checked out by a worktree"]
        if unsafe_reasons:
            print(f"retain worktree {entry.path}: {', '.join(unsafe_reasons)}")
            failures += 1
            continue
        if not apply:
            print(f"audit: would remove clean merged worktree {entry.path}")
            continue
        run(["git", "worktree", "remove", str(entry.path)])
        print(f"removed worktree {entry.path}")
    if apply:
        run(["git", "worktree", "prune"])
    for branch in run(["git", "for-each-ref", "--format=%(refname:short)", "refs/heads"]).splitlines():
        entry = branch_worktrees.get(branch)
        reasons = retain_reasons(
            branch=branch,
            default=default,
            merged=is_merged(branch, default),
            checked_out=entry is not None and entry.path.exists(),
            is_dirty=entry is not None and entry.path.exists() and dirty(entry.path),
        )
        if reasons:
            print(f"retain branch {branch}: {', '.join(reasons)}")
            if branch != default:
                failures += 1
            continue
        if not apply:
            print(f"audit: would delete local branch {branch}")
            continue
        delete_local_branch(branch, default)
        print(f"deleted local branch {branch}")
    return failures


def delete_local_branch(branch: str, default: str) -> None:
    if is_ancestor(branch, default):
        run(["git", "branch", "-d", branch])
        return
    if not same_tree(branch, default):
        raise RuntimeError(f"refusing to delete local branch {branch}: its tree changed")
    run(["git", "branch", "-D", branch])


def remote_branch_exists(branch: str) -> bool:
    completed = subprocess.run(
        ["git", "ls-remote", "--exit-code", "--heads", "origin", f"refs/heads/{branch}"],
        check=False,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
    )
    if completed.returncode == 0:
        return True
    if completed.returncode == 2:
        return False
    raise RuntimeError(f"remote branch lookup failed: {completed.stdout}")


def fetch_remote_tracking(branch: str) -> None:
    run([
        "git", "fetch", "origin",
        f"refs/heads/{branch}:refs/remotes/origin/{branch}",
    ])


def remote_cleanup(default: str, branch: str, apply: bool) -> int:
    if branch == default:
        print(f"retain remote branch {branch}: default branch")
        return 1
    fetch_remote_tracking(default)
    if not remote_branch_exists(branch):
        print(f"remote branch {branch} already deleted")
        return 0
    fetch_remote_tracking(branch)
    verified_tip = run([
        "git", "rev-parse", "--verify", f"refs/remotes/origin/{branch}",
    ]).strip()
    if not is_merged(f"origin/{branch}", default):
        print(f"retain remote branch {branch}: not merged into origin/{default}")
        return 1
    if not apply:
        print(f"audit: would delete remote branch {branch}")
        return 0
    run([
        "git", "push", f"--force-with-lease=refs/heads/{branch}:{verified_tip}",
        "origin", "--delete", branch,
    ])
    print(f"deleted remote branch {branch}")
    return 0


@isolated_git_fixture()
def self_test() -> None:
    assert release_errors(None, "v0.5.6") == ["GitHub Release v0.5.6 does not exist."]
    assert release_errors({"isDraft": False, "isPrerelease": False}, "v0.5.6") == []
    assert release_errors({"isDraft": True, "isPrerelease": False}, "v0.5.6")
    assert retain_reasons(
        branch="release/v0.5.6",
        default="master",
        merged=True,
        checked_out=False,
        is_dirty=False,
    ) == []
    assert retain_reasons(
        branch="master",
        default="master",
        merged=False,
        checked_out=True,
        is_dirty=True,
    ) == [
        "default branch",
        "not merged into refreshed default branch",
        "checked out by a worktree",
        "worktree has uncommitted changes",
    ]
    _self_test_remote_cleanup()
    _self_test_merge_strategies()
    _self_test_local_cleanup_squash_merge()
    _self_test_remote_deletion_lease()
    _self_test_remote_branch_lookup()
    _self_test_failure_diagnostic()


def _self_test_remote_cleanup() -> None:
    original_run = run
    original_merged = is_merged
    original_exists = remote_branch_exists
    commands: list[list[str]] = []
    expected_tip = "a" * 40

    def fake_run(command: list[str], *, cwd: Path | None = None) -> str:
        commands.append(command)
        return f"{expected_tip}\n" if command[1] == "rev-parse" else ""

    try:
        globals()["run"] = fake_run
        globals()["remote_branch_exists"] = lambda _branch: False
        assert remote_cleanup("master", "release/v0.5.6", apply=True) == 0
        assert commands == [["git", "fetch", "origin", "refs/heads/master:refs/remotes/origin/master"]]
        commands.clear()
        globals()["remote_branch_exists"] = lambda _branch: True
        globals()["is_merged"] = lambda _branch, _default: False
        assert remote_cleanup("master", "release/v0.5.6", apply=False) == 1
        assert commands == [
            ["git", "fetch", "origin", "refs/heads/master:refs/remotes/origin/master"],
            ["git", "fetch", "origin", "refs/heads/release/v0.5.6:refs/remotes/origin/release/v0.5.6"],
            ["git", "rev-parse", "--verify", "refs/remotes/origin/release/v0.5.6"],
        ]
        commands.clear()
        globals()["is_merged"] = lambda _branch, _default: True
        assert remote_cleanup("master", "release/v0.5.6", apply=False) == 0
        assert commands == [
            ["git", "fetch", "origin", "refs/heads/master:refs/remotes/origin/master"],
            ["git", "fetch", "origin", "refs/heads/release/v0.5.6:refs/remotes/origin/release/v0.5.6"],
            ["git", "rev-parse", "--verify", "refs/remotes/origin/release/v0.5.6"],
        ]
        commands.clear()
        assert remote_cleanup("master", "release/v0.5.6", apply=True) == 0
        assert commands == [
            ["git", "fetch", "origin", "refs/heads/master:refs/remotes/origin/master"],
            ["git", "fetch", "origin", "refs/heads/release/v0.5.6:refs/remotes/origin/release/v0.5.6"],
            ["git", "rev-parse", "--verify", "refs/remotes/origin/release/v0.5.6"],
            ["git", "push", f"--force-with-lease=refs/heads/release/v0.5.6:{expected_tip}", "origin", "--delete", "release/v0.5.6"],
        ]
        assert all("--force" not in command for command in commands)
    finally:
        globals()["run"] = original_run
        globals()["is_merged"] = original_merged
        globals()["remote_branch_exists"] = original_exists


def _self_test_merge_strategies() -> None:
    """Ensure both ancestry and squash integration are accepted."""
    with tempfile.TemporaryDirectory(prefix="kdv-cleanup-merge-") as directory:
        root = Path(directory)
        run(["git", "init", "-b", "master", str(root)])
        run(["git", "config", "user.name", "Cleanup Test"], cwd=root)
        run(["git", "config", "user.email", "cleanup@example.invalid"], cwd=root)
        (root / "state").write_text("base\n", encoding="utf-8")
        run(["git", "add", "state"], cwd=root)
        run(["git", "commit", "-m", "base"], cwd=root)
        _self_test_regular_merge(root)
        _self_test_unmerged_release(root)
        _self_test_squash_merge(root)


def _self_test_regular_merge(root: Path) -> None:
    # 通常mergeではrelease tipがdefaultの履歴に残る。
    run(["git", "switch", "-c", "release/merge"], cwd=root)
    (root / "state").write_text("merge\n", encoding="utf-8")
    run(["git", "commit", "-am", "release"], cwd=root)
    merge_tip = run(["git", "rev-parse", "HEAD"], cwd=root).strip()
    run(["git", "switch", "master"], cwd=root)
    run(["git", "merge", "--no-ff", "release/merge", "-m", "merge"], cwd=root)
    run(["git", "update-ref", "refs/remotes/origin/master", "HEAD"], cwd=root)
    assert _is_merged_at(root, merge_tip, "master")


def _self_test_unmerged_release(root: Path) -> None:
    # defaultとtreeが異なるrelease branchは未統合として保持する。
    run(["git", "switch", "-c", "release/unmerged"], cwd=root)
    (root / "state").write_text("unmerged\n", encoding="utf-8")
    run(["git", "commit", "-am", "unmerged release"], cwd=root)
    unmerged_tip = run(["git", "rev-parse", "HEAD"], cwd=root).strip()
    assert not _is_merged_at(root, unmerged_tip, "master")


def _self_test_squash_merge(root: Path) -> None:
    # squash mergeでは祖先関係がないが、統合後のtreeは同一になる。
    run(["git", "switch", "master"], cwd=root)
    run(["git", "switch", "-c", "release/squash"], cwd=root)
    (root / "state").write_text("squash\n", encoding="utf-8")
    run(["git", "commit", "-am", "squash"], cwd=root)
    squash_tip = run(["git", "rev-parse", "HEAD"], cwd=root).strip()
    run(["git", "switch", "master"], cwd=root)
    run(["git", "merge", "--squash", "release/squash"], cwd=root)
    run(["git", "commit", "-m", "squash merge"], cwd=root)
    run(["git", "update-ref", "refs/remotes/origin/master", "HEAD"], cwd=root)
    assert not _is_ancestor_at(root, squash_tip, "origin/master")
    assert _is_merged_at(root, squash_tip, "master")


def _self_test_local_cleanup_squash_merge() -> None:
    with tempfile.TemporaryDirectory(prefix="kdv-cleanup-local-squash-") as directory:
        root = Path(directory)
        remote = root / "origin.git"
        repository = root / "repository"
        run(["git", "init", "--bare", str(remote)])
        run(["git", "init", "-b", "master", str(repository)])
        run(["git", "config", "user.name", "Cleanup Test"], cwd=repository)
        run(["git", "config", "user.email", "cleanup@example.invalid"], cwd=repository)
        (repository / "state").write_text("base\n", encoding="utf-8")
        run(["git", "add", "state"], cwd=repository)
        run(["git", "commit", "-m", "base"], cwd=repository)
        run(["git", "remote", "add", "origin", str(remote)], cwd=repository)
        run(["git", "push", "--set-upstream", "origin", "master"], cwd=repository)
        _self_test_push_squash_release(repository)

        with contextlib.chdir(repository):
            assert local_cleanup("master", apply=True) == 0
            assert not _local_branch_exists("release/squash")
            assert _remote_branch_exists("release/squash")


def _self_test_push_squash_release(repository: Path) -> None:
    run(["git", "switch", "-c", "release/squash"], cwd=repository)
    (repository / "state").write_text("squash\n", encoding="utf-8")
    run(["git", "commit", "-am", "squash release"], cwd=repository)
    run(["git", "push", "origin", "release/squash"], cwd=repository)
    run(["git", "switch", "master"], cwd=repository)
    run(["git", "merge", "--squash", "release/squash"], cwd=repository)
    run(["git", "commit", "-m", "squash merge"], cwd=repository)
    run(["git", "push", "origin", "master"], cwd=repository)


def _local_branch_exists(branch: str) -> bool:
    return subprocess.run(
        ["git", "show-ref", "--verify", "--quiet", f"refs/heads/{branch}"],
        check=False,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    ).returncode == 0


def _remote_branch_exists(branch: str) -> bool:
    return subprocess.run(
        ["git", "ls-remote", "--exit-code", "--heads", "origin", f"refs/heads/{branch}"],
        check=False,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    ).returncode == 0


def _is_merged_at(root: Path, branch: str, default: str) -> bool:
    return is_merged(branch, default, cwd=root)


def _is_ancestor_at(root: Path, branch: str, default_ref: str) -> bool:
    return subprocess.run(
        ["git", "merge-base", "--is-ancestor", branch, default_ref],
        check=False,
        cwd=root,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    ).returncode == 0


def _self_test_remote_deletion_lease() -> None:
    branch = "release/v0.5.6"
    ref = f"refs/heads/{branch}"
    with tempfile.TemporaryDirectory(prefix="kdv-cleanup-lease-") as directory:
        root = Path(directory)
        remote = root / "remote.git"
        writer = root / "writer"
        auditor = root / "auditor"
        run(["git", "init", "--bare", str(remote)])
        run(["git", "clone", str(remote), str(writer)])
        run(["git", "config", "user.name", "Cleanup Test"], cwd=writer)
        run(["git", "config", "user.email", "cleanup@example.invalid"], cwd=writer)
        run(["git", "commit", "--allow-empty", "-m", "base"], cwd=writer)
        run(["git", "push", "origin", "HEAD:refs/heads/master"], cwd=writer)
        run(["git", "switch", "-c", branch], cwd=writer)
        run(["git", "push", "origin", branch], cwd=writer)
        run(["git", "clone", str(remote), str(auditor)])
        original_tip = run(["git", "rev-parse", f"refs/remotes/origin/{branch}"], cwd=auditor).strip()

        run(["git", "commit", "--allow-empty", "-m", "new remote tip"], cwd=writer)
        run(["git", "push", "origin", branch], cwd=writer)
        new_tip = run(["git", "rev-parse", "HEAD"], cwd=writer).strip()
        rejected = subprocess.run(
            ["git", "push", f"--force-with-lease={ref}:{original_tip}", "origin", "--delete", branch],
            cwd=auditor,
            check=False,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
        )
        assert rejected.returncode != 0, "stale lease deleted an advanced release branch"
        assert run(["git", "ls-remote", "origin", ref], cwd=auditor).split()[0] == new_tip

        run(["git", "fetch", "origin", f"{ref}:refs/remotes/origin/{branch}"], cwd=auditor)
        refreshed_tip = run(["git", "rev-parse", f"refs/remotes/origin/{branch}"], cwd=auditor).strip()
        assert refreshed_tip == new_tip
        run(["git", "push", f"--force-with-lease={ref}:{refreshed_tip}", "origin", "--delete", branch], cwd=auditor)
        assert not run(["git", "ls-remote", "origin", ref], cwd=auditor).strip()


def _self_test_remote_branch_lookup() -> None:
    original_run = subprocess.run
    status = 0
    commands: list[list[str]] = []

    def fake_run(command: list[str], **_kwargs: object) -> subprocess.CompletedProcess[str]:
        commands.append(command)
        return subprocess.CompletedProcess(command, status, stdout="lookup failed")

    try:
        subprocess.run = fake_run
        assert remote_branch_exists("release/v0.5.6")
        status = 2
        assert not remote_branch_exists("release/v0.5.6")
        status = 128
        try:
            remote_branch_exists("release/v0.5.6")
        except RuntimeError as error:
            assert "lookup failed" in str(error)
        else:
            raise AssertionError("remote lookup failure was treated as a deleted branch")
        assert commands == [
            ["git", "ls-remote", "--exit-code", "--heads", "origin", "refs/heads/release/v0.5.6"]
        ] * 3
    finally:
        subprocess.run = original_run


def _self_test_failure_diagnostic() -> None:
    original_argv = sys.argv
    original_release = published_release
    stderr = io.StringIO()
    try:
        sys.argv = [
            "post-release-cleanup.py", "--repo", "owner/repo", "--version", "v0.5.6",
            "--scope", "remote", "--branch", "release/v0.5.6",
        ]
        globals()["published_release"] = lambda _repository, _version: [
            "GitHub Release v0.5.6 does not exist."
        ]
        with contextlib.redirect_stderr(stderr):
            assert main() == 1
        assert "GitHub Release v0.5.6 does not exist." in stderr.getvalue()
    finally:
        sys.argv = original_argv
        globals()["published_release"] = original_release


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", required=False)
    parser.add_argument("--version", required=False)
    parser.add_argument("--scope", choices=("local", "remote"), required=False)
    parser.add_argument("--branch", required=False)
    parser.add_argument("--apply", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        print("post-release cleanup self-test passed")
        return 0
    if not args.repo or not args.version or not args.scope:
        parser.error("--repo, --version, and --scope are required unless --self-test is used")
    if args.scope == "remote" and not args.branch:
        parser.error("--branch is required for remote cleanup")
    try:
        errors = published_release(args.repo, args.version)
        if errors:
            for error in errors:
                print(f"post-release cleanup: {error}", file=sys.stderr)
            return 1
        default = default_branch(args.repo)
        return (
            remote_cleanup(default, args.branch, args.apply)
            if args.scope == "remote"
            else local_cleanup(default, args.apply)
        )
    except (RuntimeError, ValueError, json.JSONDecodeError) as error:
        print(f"post-release cleanup: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
