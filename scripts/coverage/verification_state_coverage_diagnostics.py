from __future__ import annotations
import os
import re
import subprocess
import sys
from pathlib import Path
from verification_state_identity import current_identity


def unresolved_coverage_failure(receipt: dict[str, object]) -> dict[str, object] | None:
    failures = receipt.get("coverage_failures", [])
    assert isinstance(failures, list)
    for failure in reversed(failures):
        if isinstance(failure, dict) and failure.get("resolved_at") is None:
            return failure
    return None


def focus_passed_for_current_source(receipt: dict[str, object], source: str, current_head: str, current_digest: str) -> bool:
    focuses = receipt.get("focuses", {})
    assert isinstance(focuses, dict)
    focus = focuses.get(source)
    return bool(
        isinstance(focus, dict)
        and focus.get("state") == "passed"
        and focus.get("exit_code") == 0
        and focus.get("head") == current_head
        and focus.get("input_digest") == current_digest
        and tuple(focus.get("command", ()))[:2] == (sys.executable, str(Path(receipt["repository"]) / "scripts/coverage/focus.py"))
    )


def coverage_targets_from_output(repo: Path, output: str) -> list[str]:
    targets: set[str] = set()
    for header in ("Uncovered Lines:", "Uncovered Functions:"):
        _, marker, tail = output.partition(header)
        if not marker:
            continue
        for matched in re.finditer(r"(?m)^(?P<path>.+?\.rs):(?:\s|\d)", tail):
            candidate = Path(matched.group("path"))
            path = (candidate if candidate.is_absolute() else repo / candidate).resolve()
            try:
                relative = path.relative_to(repo.resolve()).as_posix()
            except ValueError:
                continue
            if "/src/" in path.as_posix() and path.suffix == ".rs" and not path.name.endswith(("_test.rs", "_tests.rs")):
                targets.add(relative)
    for raw in output.splitlines():
        matched = re.match(
            r"^(?P<path>[\w./-]+\.rs)\s+\d+\s+\d+\s+\S+\s+\d+\s+(?P<function_miss>\d+)\s+\S+\s+\d+\s+(?P<line_miss>\d+)\s+\S+",
            raw.strip(),
        )
        if not matched or (int(matched.group("function_miss")) == 0 and int(matched.group("line_miss")) == 0):
            continue
        candidate = Path(matched.group("path"))
        paths = (repo / candidate, repo / "crates/katana-document-viewer/src" / candidate)
        for path in paths:
            path = path.resolve()
            try:
                relative = path.relative_to(repo.resolve()).as_posix()
            except ValueError:
                continue
            if path.is_file() and "/src/" in path.as_posix() and not path.name.endswith(("_test.rs", "_tests.rs")):
                targets.add(relative)
                break
    return sorted(targets)


def coverage_targets_from_log(repo: Path, log: Path) -> list[str]:
    """Parse a tee'd coverage log without retaining the complete output in memory."""
    targets: set[str] = set()
    uncovered_section = False
    with log.open(encoding="utf-8", errors="replace") as input_file:
        for raw in input_file:
            if raw.strip() in {"Uncovered Lines:", "Uncovered Functions:"}:
                uncovered_section = True
                continue
            if uncovered_section:
                named = re.match(r"^(?P<path>.+?\.rs):(?:\s|\d)", raw.strip())
                if named:
                    path = Path(named.group("path"))
                    path = (path if path.is_absolute() else repo / path).resolve()
                    try:
                        relative = path.relative_to(repo.resolve()).as_posix()
                    except ValueError:
                        relative = ""
                    if relative and path.is_file() and "/src/" in path.as_posix() and not path.name.endswith(("_test.rs", "_tests.rs")):
                        targets.add(relative)
            matched = re.match(
                r"^(?P<path>[\w./-]+\.rs)\s+\d+\s+\d+\s+\S+\s+\d+\s+(?P<function_miss>\d+)\s+\S+\s+\d+\s+(?P<line_miss>\d+)\s+\S+",
                raw.strip(),
            )
            if not matched or (int(matched.group("function_miss")) == 0 and int(matched.group("line_miss")) == 0):
                continue
            candidate = Path(matched.group("path"))
            for path in (repo / candidate, repo / "crates/katana-document-viewer/src" / candidate):
                path = path.resolve()
                try:
                    relative = path.relative_to(repo.resolve()).as_posix()
                except ValueError:
                    continue
                if path.is_file() and "/src/" in path.as_posix() and not path.name.endswith(("_test.rs", "_tests.rs")):
                    targets.add(relative)
                    break
    return sorted(targets)


def coverage_restart_errors(value: dict[str, object], current_head: str, current_digest: str) -> list[str]:
    failure = unresolved_coverage_failure(value)
    if not failure:
        return []
    targets = failure.get("targets", [])
    if isinstance(targets, list) and targets:
        missing = [source for source in targets if isinstance(source, str) and not focus_passed_for_current_source(value, source, current_head, current_digest)]
        if missing:
            return ["coverage previously failed; focused coverage must pass for: " + ", ".join(missing)]
        return []
    if failure.get("reproduced_head") == current_head and failure.get("reproduced_digest") == current_digest:
        return []
    return ["coverage failed without extractable targets; manual or unrelated focus cannot reopen coverage"]


def reproduce_failed_tests(repo: Path, receipt: Path, value: dict[str, object], head: str, digest: str) -> None:
    """Re-run identifiable failed coverage tests before allowing a full retry."""
    failure = unresolved_coverage_failure(value)
    if not failure or failure.get("targets"):
        return
    log = Path(str(failure.get("log", "")))
    if not log.is_file():
        return
    output = log.read_text(encoding="utf-8", errors="replace")
    names = sorted(set(re.findall(r"(?m)^test ([A-Za-z0-9_:]+) \.\.\. FAILED\s*$", output)))
    if not names:
        return
    commands = []
    for name in names:
        command = [str(repo / "scripts/maintenance/cargo-guard"), "llvm-cov", "-p", "katana-document-viewer", "--all-targets", "--all-features", "--locked", "--no-report", "--", name, "--exact"]
        print(f"Re-running failed coverage test: {name}", flush=True)
        environment = os.environ.copy()
        environment["DEBUG"] = "true"
        result = subprocess.run(command, cwd=repo, text=True, capture_output=True, check=False, env=environment)
        commands.append({"command": command, "exit_code": result.returncode})
        if result.returncode or f"test {name} ... ok" not in result.stdout:
            return
    if current_identity(repo, receipt) != (head, digest):
        return
    failure.update({"reproduced_head": head, "reproduced_digest": digest, "reproduction": commands})
