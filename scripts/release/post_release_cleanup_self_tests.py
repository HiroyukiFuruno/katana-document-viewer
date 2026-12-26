from __future__ import annotations
import contextlib
import subprocess
import tempfile
from pathlib import Path
from git_fixture_environment import isolated_git_fixture
from post_release_cleanup_cleanup_decisions import run, release_errors, retain_reasons
from post_release_cleanup_self_tests_merges import _self_test_merge_strategies
from post_release_cleanup_cleanup_operations import local_cleanup, remote_cleanup
import post_release_cleanup_cleanup_operations as cleanup_operations
from post_release_cleanup_self_tests_remote import _self_test_remote_deletion_lease, _self_test_remote_branch_lookup, _self_test_failure_diagnostic
from unittest.mock import patch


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
    commands: list[list[str]] = []
    expected_tip = "a" * 40

    def fake_run(command: list[str], *, cwd: Path | None = None) -> str:
        commands.append(command)
        return f"{expected_tip}\n" if command[1] == "rev-parse" else ""

    with patch.object(cleanup_operations, "run", fake_run), patch.object(
        cleanup_operations, "remote_branch_exists", lambda _branch: False
    ):
        assert remote_cleanup("master", "release/v0.5.6", apply=True) == 0
    assert commands == [["git", "fetch", "origin", "refs/heads/master:refs/remotes/origin/master"]]
    commands.clear()
    with patch.object(cleanup_operations, "run", fake_run), patch.object(
        cleanup_operations, "remote_branch_exists", lambda _branch: True
    ), patch.object(cleanup_operations, "is_merged", lambda _branch, _default: False):
        assert remote_cleanup("master", "release/v0.5.6", apply=False) == 1
    assert commands == [
        ["git", "fetch", "origin", "refs/heads/master:refs/remotes/origin/master"],
        ["git", "fetch", "origin", "refs/heads/release/v0.5.6:refs/remotes/origin/release/v0.5.6"],
        ["git", "rev-parse", "--verify", "refs/remotes/origin/release/v0.5.6"],
    ]
    commands.clear()
    with patch.object(cleanup_operations, "run", fake_run), patch.object(
        cleanup_operations, "remote_branch_exists", lambda _branch: True
    ), patch.object(cleanup_operations, "is_merged", lambda _branch, _default: True):
        assert remote_cleanup("master", "release/v0.5.6", apply=False) == 0
    assert commands == [
        ["git", "fetch", "origin", "refs/heads/master:refs/remotes/origin/master"],
        ["git", "fetch", "origin", "refs/heads/release/v0.5.6:refs/remotes/origin/release/v0.5.6"],
        ["git", "rev-parse", "--verify", "refs/remotes/origin/release/v0.5.6"],
    ]
    commands.clear()
    with patch.object(cleanup_operations, "run", fake_run), patch.object(
        cleanup_operations, "remote_branch_exists", lambda _branch: True
    ), patch.object(cleanup_operations, "is_merged", lambda _branch, _default: True):
        assert remote_cleanup("master", "release/v0.5.6", apply=True) == 0
    assert commands == [
        ["git", "fetch", "origin", "refs/heads/master:refs/remotes/origin/master"],
        ["git", "fetch", "origin", "refs/heads/release/v0.5.6:refs/remotes/origin/release/v0.5.6"],
        ["git", "rev-parse", "--verify", "refs/remotes/origin/release/v0.5.6"],
        ["git", "push", f"--force-with-lease=refs/heads/release/v0.5.6:{expected_tip}", "origin", "--delete", "release/v0.5.6"],
    ]
    assert all("--force" not in command for command in commands)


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
