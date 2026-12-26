from __future__ import annotations
import subprocess
import tempfile
from pathlib import Path
from post_release_cleanup_cleanup_decisions import is_merged, run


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
