from __future__ import annotations
import json
import sys
import tomllib
from pathlib import Path
from typing import Iterable
from verify_issue_governance_common import ISSUE_URL, REQUIRED_EVIDENCE, ZERO_SHA
from verify_issue_governance_git_queries import run, repository_from_origin, default_branch, changed_files, commit_text, dependency_change, manifest_at_commit, has_source_override, dependency_sections, section_has_external_override


def manifest_override_errors(files: Iterable[str], local_sha: str) -> list[str]:
    errors: list[str] = []
    manifests = {filename for filename in files if Path(filename).name == "Cargo.toml"}
    if manifests:
        # 所属やpackage名の変更は未変更の依存元にも影響するため、同commitの全manifestを検査する。
        manifests.update(
            filename
            for filename in run(["git", "ls-tree", "-rz", "--name-only", local_sha]).split("\0")
            if Path(filename).name == "Cargo.toml"
        )
    for filename in sorted(manifests):
        content = manifest_at_commit(local_sha, filename)
        if content is None:
            continue
        manifest = tomllib.loads(content)
        override_tables = (manifest.get("patch"), manifest.get("replace"))
        if any(has_source_override(section) for section in override_tables) or any(
            section_has_external_override(section, filename, local_sha)
            for section in dependency_sections(manifest)
            if not any(section is table for table in override_tables)
        ):
            errors.append(f"{filename} declares a path or git dependency override.")
    return errors


def issue_reference_errors(commit_messages: str, repository: str) -> tuple[list[str], int | None]:
    matches = [match for match in ISSUE_URL.finditer(commit_messages) if match["repository"] == repository]
    if not matches:
        return [f"non-default branch pushes require an Open Issue URL for {repository}."], None
    return [], int(matches[-1]["number"])


def issue_evidence_errors(issue: dict[str, object], dependency_updated: bool) -> list[str]:
    if issue.get("state") != "OPEN":
        return ["referenced Issue must remain open while the branch is pushed."]
    if not dependency_updated:
        return []
    body = issue.get("body", "")
    comments = issue.get("comments", [])
    if not isinstance(body, str) or not isinstance(comments, list):
        return ["referenced Issue response has invalid evidence fields."]
    evidence = "\n".join(
        [body, *[comment.get("body", "") for comment in comments if isinstance(comment, dict)]]
    )
    return [
        f"referenced Issue lacks {name}."
        for name, expression in REQUIRED_EVIDENCE.items()
        if expression.search(evidence) is None
    ]


def issue_payload(repository: str, number: int) -> dict[str, object]:
    payload = json.loads(
        run(
            [
                "gh",
                "issue",
                "view",
                str(number),
                "--repo",
                repository,
                "--json",
                "state,body,comments",
            ]
        )
    )
    if not isinstance(payload, dict):
        raise ValueError("referenced Issue response must be an object")
    return payload


def validate_update(
    *,
    local_ref: str,
    local_sha: str,
    remote_ref: str,
    remote_sha: str,
    repository: str,
    default: str,
) -> list[str]:
    if local_sha == ZERO_SHA or not remote_ref.startswith("refs/heads/") or remote_ref == f"refs/heads/{default}":
        return []
    files = changed_files(local_sha, remote_sha)
    errors = manifest_override_errors(files, local_sha)
    reference_errors, number = issue_reference_errors(commit_text(local_sha, remote_sha, default), repository)
    errors.extend(reference_errors)
    if number is not None:
        errors.extend(issue_evidence_errors(issue_payload(repository, number), dependency_change(files)))
    return errors


def parse_push_updates(stream: Iterable[str]) -> list[tuple[str, str, str, str]]:
    updates: list[tuple[str, str, str, str]] = []
    for line in stream:
        fields = line.strip().split()
        if not fields:
            continue
        if len(fields) != 4:
            raise ValueError("pre-push input must contain local-ref local-sha remote-ref remote-sha")
        updates.append((fields[0], fields[1], fields[2], fields[3]))
    return updates


def validate_push() -> list[str]:
    repository = repository_from_origin(run(["git", "remote", "get-url", "origin"]))
    default = default_branch()
    errors: list[str] = []
    for local_ref, local_sha, remote_ref, remote_sha in parse_push_updates(sys.stdin):
        update_errors = validate_update(
            local_ref=local_ref,
            local_sha=local_sha,
            remote_ref=remote_ref,
            remote_sha=remote_sha,
            repository=repository,
            default=default,
        )
        errors.extend(f"{remote_ref}: {error}" for error in update_errors)
    return errors
