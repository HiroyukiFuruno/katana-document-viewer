from __future__ import annotations
import tomllib
from git_fixture_environment import isolated_git_fixture
from verify_issue_governance_common import ZERO_SHA
from verify_issue_governance_git_queries import changed_files, commit_text, dependency_change, has_source_override, dependency_sections, repository_from_origin
from verify_issue_governance_rules import manifest_override_errors, issue_reference_errors, issue_evidence_errors, issue_payload, validate_update, parse_push_updates
from verify_issue_governance_workspace_checks import _self_test_delegate_failure, _self_test_master_merge_reference, _self_test_new_branch_range, _self_test_workspace_dependencies
from verify_issue_governance_delegate_checks import _self_test_delegate_replays_updates, _self_test_hook_installer
import verify_issue_governance_rules as governance_rules


@isolated_git_fixture()
def self_test() -> None:
    assert repository_from_origin("https://github.com/HiroyukiFuruno/katana-document-viewer.git") == (
        "HiroyukiFuruno/katana-document-viewer"
    )
    assert repository_from_origin("git@github.com:HiroyukiFuruno/katana-document-viewer.git") == (
        "HiroyukiFuruno/katana-document-viewer"
    )
    try:
        repository_from_origin("https://example.invalid/repository")
    except ValueError:
        pass
    else:
        raise AssertionError("non-GitHub remotes must be rejected")
    reference_errors, number = issue_reference_errors(
        "Refs https://github.com/HiroyukiFuruno/katana-document-viewer/issues/43",
        "HiroyukiFuruno/katana-document-viewer",
    )
    assert reference_errors == [] and number == 43
    assert issue_reference_errors("Refs #43", "HiroyukiFuruno/katana-document-viewer")[0]
    issue = {
        "state": "OPEN",
        "body": "\n".join(
            (
                "Upstream registry: katana-ui-core 0.3.15",
                "Migration: no API changes",
                "Manifest: Cargo.toml",
                "Lockfile: Cargo.lock",
                "Verification: just release-check",
            )
        ),
        "comments": [],
    }
    assert issue_evidence_errors(issue, True) == []
    assert issue_evidence_errors({**issue, "state": "CLOSED"}, False)
    assert "lockfile acknowledgement" in issue_evidence_errors(
        {**issue, "body": issue["body"].replace("Lockfile: Cargo.lock\n", "")}, True
    )[0]
    assert dependency_change({"Cargo.lock"})
    assert not dependency_change({"README.md"})
    override_manifests = (
        '[dependencies]\nlocal = { path = "../local" }\n',
        '[dependencies.local]\npath = "../local"\n',
        '[target."cfg(windows)".build-dependencies.tool]\ngit = "https://example.invalid/tool"\n',
        '[workspace.dependencies.local]\npath = "../local"\n',
        '[patch.crates-io]\nlocal = { path = "../local" }\n',
        '[replace]\n"local:1.0.0" = { git = "https://example.invalid/local" }\n',
    )
    assert all(
        any(has_source_override(section) for section in dependency_sections(tomllib.loads(content)))
        for content in override_manifests
    )
    assert not any(
        has_source_override(section)
        for section in dependency_sections(tomllib.loads('[dependencies]\nregistry = "1.0"\n'))
    )
    assert parse_push_updates([f"refs/heads/release/v0.5.6 a refs/heads/release/v0.5.6 {ZERO_SHA}\n"])
    try:
        parse_push_updates(["invalid\n"])
    except ValueError:
        pass
    else:
        raise AssertionError("malformed pre-push input must be rejected")
    _self_test_validate_update(issue)
    _self_test_new_branch_range()
    _self_test_master_merge_reference()
    _self_test_workspace_dependencies()
    _self_test_delegate_failure()
    _self_test_delegate_replays_updates()
    _self_test_hook_installer()


def _self_test_validate_update(issue: dict[str, object]) -> None:
    original_files = changed_files
    original_messages = commit_text
    original_issue = issue_payload
    original_overrides = manifest_override_errors
    try:
        governance_rules.changed_files = lambda _local, _remote: {"README.md"}
        governance_rules.commit_text = lambda _local, _remote, _default: (
            "Refs https://github.com/HiroyukiFuruno/katana-document-viewer/issues/43"
        )
        governance_rules.issue_payload = lambda _repository, _number: issue
        governance_rules.manifest_override_errors = lambda _files, _sha: []
        assert not validate_update(
            local_ref="refs/tags/v0.5.6",
            local_sha="a" * 40,
            remote_ref="refs/tags/v0.5.6",
            remote_sha=ZERO_SHA,
            repository="HiroyukiFuruno/katana-document-viewer",
            default="master",
        )
        assert not validate_update(
            local_ref="refs/heads/release/v0.5.6",
            local_sha="a" * 40,
            remote_ref="refs/heads/release/v0.5.6",
            remote_sha="b" * 40,
            repository="HiroyukiFuruno/katana-document-viewer",
            default="master",
        )
        governance_rules.changed_files = lambda _local, _remote: {"Cargo.lock"}
        governance_rules.issue_payload = lambda _repository, _number: {
            **issue,
            "body": str(issue["body"]).replace("Lockfile: Cargo.lock\n", ""),
        }
        assert "lockfile acknowledgement" in validate_update(
            local_ref="refs/heads/release/v0.5.6",
            local_sha="a" * 40,
            remote_ref="refs/heads/release/v0.5.6",
            remote_sha="b" * 40,
            repository="HiroyukiFuruno/katana-document-viewer",
            default="master",
        )[0]
        governance_rules.issue_payload = lambda _repository, _number: issue
        governance_rules.manifest_override_errors = lambda _files, _sha: [
            "Cargo.toml declares a path or git dependency override."
        ]
        assert "path or git dependency override" in validate_update(
            local_ref="refs/heads/release/v0.5.6",
            local_sha="a" * 40,
            remote_ref="refs/heads/release/v0.5.6",
            remote_sha="b" * 40,
            repository="HiroyukiFuruno/katana-document-viewer",
            default="master",
        )[0]
        governance_rules.commit_text = lambda _local, _remote, _default: "no issue reference"
        assert "Open Issue URL" in validate_update(
            local_ref="refs/heads/release/v0.5.6",
            local_sha="a" * 40,
            remote_ref="refs/heads/release/v0.5.6",
            remote_sha="b" * 40,
            repository="HiroyukiFuruno/katana-document-viewer",
            default="master",
        )[1]
    finally:
        governance_rules.changed_files = original_files
        governance_rules.commit_text = original_messages
        governance_rules.issue_payload = original_issue
        governance_rules.manifest_override_errors = original_overrides
