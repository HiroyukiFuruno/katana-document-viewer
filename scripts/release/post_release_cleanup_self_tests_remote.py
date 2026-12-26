from __future__ import annotations
import contextlib
import io
import subprocess
import sys
import tempfile
from pathlib import Path
from post_release_cleanup_cleanup_decisions import run, published_release
from post_release_cleanup_cleanup_operations import remote_branch_exists
import post_release_cleanup_cli as cleanup_cli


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
    from post_release_cleanup_cli import main
    original_argv = sys.argv
    original_release = published_release
    stderr = io.StringIO()
    try:
        sys.argv = [
            "post-release-cleanup.py", "--repo", "owner/repo", "--version", "v0.5.6",
            "--scope", "remote", "--branch", "release/v0.5.6",
        ]
        cleanup_cli.published_release = lambda _repository, _version: [
            "GitHub Release v0.5.6 does not exist."
        ]
        with contextlib.redirect_stderr(stderr):
            assert main() == 1
        assert "GitHub Release v0.5.6 does not exist." in stderr.getvalue()
    finally:
        sys.argv = original_argv
        cleanup_cli.published_release = original_release
