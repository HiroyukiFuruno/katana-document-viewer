from __future__ import annotations
import subprocess
from pathlib import Path
from post_release_cleanup_cleanup_decisions import run, worktrees, is_merged, is_ancestor, same_tree, dirty, retain_reasons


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
