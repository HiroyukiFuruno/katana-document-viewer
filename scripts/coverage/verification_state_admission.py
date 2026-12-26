from __future__ import annotations
import os
import secrets
from pathlib import Path
from focus import parse_args, production_sources
from verification_state_common import STAGE_COMMANDS
from verification_state_coverage_diagnostics import coverage_restart_errors
from verification_state_identity import current_identity
from verification_state_identity import load_receipt
from verification_state_process_lifecycle import process_is_alive


def admission_errors(repo: Path, receipt: Path, required: list[str]) -> list[str]:
    if not receipt.exists():
        return ["verification receipt is missing"]
    value = load_receipt(repo, receipt)
    current_head, current_digest = current_identity(repo, receipt)
    if value.get("head") != current_head:
        return ["verification receipt HEAD does not match current source"]
    if value.get("input_digest") != current_digest:
        return ["verification receipt input digest does not match current source"]
    errors: list[str] = []
    stages = value["stages"]
    assert isinstance(stages, dict)
    for name in required:
        stage = stages.get(name)
        if not isinstance(stage, dict):
            errors.append(f"required stage is missing: {name}")
        elif stage.get("state") != "passed" or stage.get("exit_code") != 0:
            errors.append(f"required stage did not pass: {name}")
        elif tuple(stage.get("command", ())) != STAGE_COMMANDS.get(name):
            errors.append(f"required stage command does not match registry: {name}")
        elif stage.get("head") != current_head or stage.get("input_digest") != current_digest:
            errors.append(f"required stage source does not match current source: {name}")
    return errors


def coverage_wrapper_start_errors(repo: Path, receipt: Path) -> list[str]:
    """Admission before the wrapper creates its own running coverage state."""
    errors = admission_errors(repo, receipt, ["coverage-preflight"])
    if errors:
        return errors
    value = load_receipt(repo, receipt)
    current_head, current_digest = current_identity(repo, receipt)
    return coverage_restart_errors(value, current_head, current_digest)


def coverage_start_errors(repo: Path, receipt: Path) -> list[str]:
    """Admission inside the wrapper's `just _coverage` child only."""
    errors = admission_errors(repo, receipt, ["coverage-preflight"])
    if errors:
        return errors
    value = load_receipt(repo, receipt)
    current_head, current_digest = current_identity(repo, receipt)
    stages = value["stages"]
    assert isinstance(stages, dict)
    coverage = stages.get("coverage")
    if not isinstance(coverage, dict) or coverage.get("state") != "running":
        return ["coverage must be started by verification wrapper"]
    token = os.environ.get("KDV_COVERAGE_ADMISSION_TOKEN", "")
    expected = coverage.get("admission_token")
    runner_alive = process_is_alive(coverage.get("runner_pid"))
    if not (isinstance(expected, str) and token and runner_alive and secrets.compare_digest(token, expected)):
        return ["coverage is already running or was interrupted"]
    return coverage_restart_errors(value, current_head, current_digest)


def validate_focus_arguments(repo: Path, arguments: list[str]) -> list[str]:
    """Accept only the KDV-local focus.py arguments, never a caller-provided root."""
    allowed = {"--package", "--test-target", "--test-filter", "--source", "--lib"}
    seen = set()
    for option in arguments:
        if not option.startswith("-"):
            continue
        if option not in allowed or option in seen:
            raise ValueError(f"unsupported or duplicate focused coverage argument: {option}")
        seen.add(option)
    if ("--lib" in seen) == ("--test-target" in seen):
        raise ValueError("focused coverage requires exactly one of --lib or --test-target")
    args = parse_args(arguments)
    if args.package != "katana-document-viewer":
        raise ValueError("focused coverage package must be katana-document-viewer")
    root = repo.resolve()
    return [source.relative_to(root).as_posix() for source in production_sources(root, args.source)]
