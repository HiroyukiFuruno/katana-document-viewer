from __future__ import annotations
import os
import subprocess
import tempfile
from pathlib import Path
from verify_issue_governance_common import ENTRYPOINT, ZERO_SHA
from verify_issue_governance_git_queries import run, changed_files, commit_text
from verify_issue_governance_rules import issue_reference_errors, manifest_override_errors


def _self_test_new_branch_range() -> None:
    with tempfile.TemporaryDirectory() as directory:
        previous = Path.cwd()
        try:
            os.chdir(directory)
            run(["git", "init", "--initial-branch=master", "--quiet"])
            run(["git", "config", "user.name", "KDV Self Test"])
            run(["git", "config", "user.email", "kdv-self-test@example.invalid"])
            Path("README.md").write_text("base\n", encoding="utf-8")
            run(["git", "add", "README.md"])
            run(["git", "commit", "--quiet", "-m", "old unrelated issue"])
            base = run(["git", "rev-parse", "HEAD"]).strip()
            run(["git", "update-ref", "refs/remotes/origin/master", base])
            Path("Cargo.toml").write_text('[dependencies.local]\npath = "../local"\n', encoding="utf-8")
            Path("Cargo.lock").write_text("lock update\n", encoding="utf-8")
            run(["git", "add", "Cargo.toml", "Cargo.lock"])
            run(["git", "commit", "--quiet", "-m", "update dependencies"])
            Path("README.md").write_text("tip\n", encoding="utf-8")
            run(["git", "add", "README.md"])
            run(["git", "commit", "--quiet", "-m", "Refs https://github.com/owner/repo/issues/43"])
            tip = run(["git", "rev-parse", "HEAD"]).strip()
            assert changed_files(tip, ZERO_SHA) == {"Cargo.toml", "Cargo.lock", "README.md"}
            messages = commit_text(tip, ZERO_SHA)
            assert "update dependencies" in messages and "old unrelated issue" not in messages
            run(["git", "switch", "--detach", "--quiet", base])
            assert manifest_override_errors({"Cargo.toml"}, tip) == [
                "Cargo.toml declares a path or git dependency override."
            ]
            assert manifest_override_errors({"Cargo.toml"}, base) == []
        finally:
            os.chdir(previous)


def _self_test_master_merge_reference() -> None:
    with tempfile.TemporaryDirectory() as directory:
        previous = Path.cwd()
        try:
            os.chdir(directory)
            run(["git", "init", "--initial-branch=master", "--quiet"])
            run(["git", "config", "user.name", "KDV Self Test"])
            run(["git", "config", "user.email", "kdv-self-test@example.invalid"])
            run(["git", "commit", "--allow-empty", "--quiet", "-m", "base"])
            run(["git", "switch", "--quiet", "-c", "release/test"])
            run(["git", "commit", "--allow-empty", "--quiet", "-m", "Refs https://github.com/owner/repo/issues/87"])
            remote_tip = run(["git", "rev-parse", "HEAD"]).strip()
            run(["git", "switch", "--quiet", "master"])
            run(["git", "commit", "--allow-empty", "--quiet", "-m", "Refs https://github.com/owner/repo/issues/83"])
            master = run(["git", "rev-parse", "HEAD"]).strip()
            run(["git", "update-ref", "refs/remotes/origin/master", master])
            run(["git", "switch", "--quiet", "release/test"])
            run(["git", "merge", "--quiet", "--no-ff", "-m", "Refs https://github.com/owner/repo/issues/87", "master"])
            tip = run(["git", "rev-parse", "HEAD"]).strip()
            errors, number = issue_reference_errors(commit_text(tip, remote_tip), "owner/repo")
            assert not errors and number == 87, "master Issue must not replace the branch Issue"
            run(["git", "remote", "add", "origin", directory])
            run(["git", "update-ref", "-d", "refs/remotes/origin/master"])
            errors, number = issue_reference_errors(commit_text(tip, remote_tip), "owner/repo")
            assert not errors and number == 87, "missing default reference must be fetched"
            run(["git", "commit", "--allow-empty", "--quiet", "-m", "no issue"])
            later_tip = run(["git", "rev-parse", "HEAD"]).strip()
            errors, _ = issue_reference_errors(commit_text(later_tip, tip), "owner/repo")
            assert errors, "an earlier branch Issue must not authorize a later push"
            run(["git", "switch", "--quiet", "-c", "release/untracked", "master"])
            run(["git", "commit", "--allow-empty", "--quiet", "-m", "no issue"])
            untracked = run(["git", "rev-parse", "HEAD"]).strip()
            errors, _ = issue_reference_errors(commit_text(untracked, master), "owner/repo")
            assert errors, "master Issue must not satisfy a branch without its own Issue"
        finally:
            os.chdir(previous)


def _workspace_fixture_commit(filename: str, content: str) -> str:
    path = Path(filename)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content, encoding="utf-8")
    run(["git", "add", "."])
    run(["git", "commit", "--quiet", "-m", "workspace fixture"])
    return run(["git", "rev-parse", "HEAD"]).strip()


def _self_test_workspace_dependencies() -> None:
    with tempfile.TemporaryDirectory() as directory:
        previous = Path.cwd()
        try:
            os.chdir(directory)
            run(["git", "init", "--initial-branch=master", "--quiet"])
            run(["git", "config", "user.name", "KDV Self Test"])
            run(["git", "config", "user.email", "kdv-self-test@example.invalid"])
            workspace = '[workspace]\nmembers = ["crates/library", "tools/storybook"]\n'
            _workspace_fixture_commit("Cargo.toml", workspace)
            _workspace_fixture_commit(
                "crates/library/Cargo.toml", '[package]\nname = "library"\nversion = "1.0.0"\n'
            )
            filename = "tools/storybook/Cargo.toml"
            package = '[package]\nname = "storybook"\nversion = "1.0.0"\n'
            allowed = (
                '[dependencies]\nlibrary = { path = "../../crates/library" }\n',
                '[dev-dependencies]\nalias = { package = "library", path = "../../crates/library" }\n',
                '[target."cfg(windows)".build-dependencies]\nlibrary = { path = "../../crates/library" }\n',
            )
            for dependency in allowed:
                tip = _workspace_fixture_commit(filename, package + dependency)
                assert manifest_override_errors({filename}, tip) == [], dependency
            _self_test_reject_external_workspace_sources(filename, package, directory)
            _workspace_fixture_commit(filename, package + allowed[0])
            tip = _workspace_fixture_commit(
                "Cargo.toml", workspace + '[workspace.dependencies]\nlibrary = { path = "crates/library" }\n'
            )
            assert manifest_override_errors({"Cargo.toml"}, tip) == []
            _self_test_excluded_workspace_member(filename, workspace)
            _self_test_changed_workspace_membership(filename, workspace)
        finally:
            os.chdir(previous)


def _self_test_reject_external_workspace_sources(filename: str, package: str, directory: str) -> None:
    _workspace_fixture_commit(
        "crates/not-member/Cargo.toml", '[package]\nname = "library"\nversion = "1.0.0"\n'
    )
    rejected = (
        '[dependencies]\nlibrary = { path = "../../../../sibling" }\n',
        '[dependencies]\nlibrary = { path = "../../crates/not-member" }\n',
        f'[dependencies]\nlibrary = {{ path = "{directory}/crates/library" }}\n',
        '[dependencies]\nwrong_name = { path = "../../crates/library" }\n',
        '[dependencies]\nlibrary = { path = "../../crates/library", git = "https://example.invalid/library" }\n',
        '[dependencies]\nlibrary = { path = "../../crates/library", nested = { path = "../sibling" } }\n',
        '[patch.crates-io]\nlibrary = { path = "../../crates/library" }\n',
        '[replace]\n"library:1.0.0" = { path = "../../crates/library" }\n',
    )
    for dependency in rejected:
        tip = _workspace_fixture_commit(filename, package + dependency)
        assert manifest_override_errors({filename}, tip), dependency


def _self_test_excluded_workspace_member(filename: str, workspace: str) -> None:
    assert manifest_override_errors({filename}, run(["git", "rev-parse", "HEAD"]).strip()) == []
    for excluded in ("crates/*", "./crates/library"):
        tip = _workspace_fixture_commit("Cargo.toml", workspace + f'exclude = ["{excluded}"]\n')
        assert manifest_override_errors({filename}, tip)
        # working treeを書き換えても、pushするcommitの所属情報を読み替えない。
        Path("Cargo.toml").write_text(workspace, encoding="utf-8")
        assert manifest_override_errors({filename}, tip)


def _self_test_changed_workspace_membership(filename: str, workspace: str) -> None:
    changes = (
        '[workspace]\nmembers = ["tools/storybook"]\n',
        workspace + 'exclude = ["crates/library"]\n',
        workspace + 'exclude = ["crates/*"]\n',
    )
    expected = [f"{filename} declares a path or git dependency override."]
    for membership in changes:
        base = _workspace_fixture_commit("Cargo.toml", workspace)
        assert manifest_override_errors({filename}, base) == []
        tip = _workspace_fixture_commit("Cargo.toml", membership)
        files = changed_files(tip, base)
        assert files == {"Cargo.toml"}
        assert manifest_override_errors(files, tip) == expected, membership
    base = _workspace_fixture_commit("Cargo.toml", workspace)
    tip = _workspace_fixture_commit("Cargo.toml", workspace + '[workspace.metadata]\nrelease = "next"\n')
    assert changed_files(tip, base) == {"Cargo.toml"}
    assert manifest_override_errors(changed_files(tip, base), tip) == []
    base = tip
    tip = _workspace_fixture_commit(
        "crates/library/Cargo.toml", '[package]\nname = "renamed-library"\nversion = "1.0.0"\n'
    )
    files = changed_files(tip, base)
    assert files == {"crates/library/Cargo.toml"}
    assert manifest_override_errors(files, tip) == expected


def _self_test_delegate_failure() -> None:
    root = Path(ENTRYPOINT).resolve().parents[2]
    environment = os.environ.copy()
    environment["KDV_PRE_PUSH_DELEGATE"] = "/usr/bin/false"
    completed = subprocess.run(
        [str(root / ".githooks/pre-push"), "origin", "https://example.invalid/repository"],
        check=False,
        input="",
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        env=environment,
        cwd=root,
    )
    if completed.returncode == 0:
        raise AssertionError("a failing existing pre-push delegate must reject the push")
