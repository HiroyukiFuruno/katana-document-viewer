from __future__ import annotations
import subprocess
from pathlib import Path
from typing import Callable
from verification_state_admission import admission_errors, validate_focus_arguments
from verification_state_identity import current_identity, load_receipt, receipt_lock, utc_now, write_receipt
from verification_state_execution import focus_command


def run_focus(
    repo: Path,
    receipt: Path,
    arguments: list[str],
    execute: Callable[[tuple[str, ...], Path], int] | None = None,
) -> int:
    sources = validate_focus_arguments(repo, arguments)
    with receipt_lock(receipt):
        errors = admission_errors(repo, receipt, ["coverage-preflight"])
        if errors:
            raise ValueError("; ".join(errors))
        value = load_receipt(repo, receipt)
        current_head, current_digest = current_identity(repo, receipt)
        command = focus_command(repo, arguments)
        stages = value["stages"]
        assert isinstance(stages, dict)
        stages["focus"] = {"state": "running", "command": list(command), "head": current_head, "input_digest": current_digest, "started_at": utc_now()}
        write_receipt(receipt, value)
        try:
            if execute is None:
                exit_code = subprocess.run(command, cwd=repo, check=False).returncode
            else:
                exit_code = execute(command, repo)
        except BaseException as error:
            focus = stages["focus"]
            assert isinstance(focus, dict)
            focus.update({"state": "aborted", "error": type(error).__name__, "finished_at": utc_now()})
            write_receipt(receipt, value)
            raise
        focus = stages["focus"]
        assert isinstance(focus, dict)
        finished_head, finished_digest = current_identity(repo, receipt)
        source_changed = (finished_head, finished_digest) != (current_head, current_digest)
        focus.update({"state": "passed" if exit_code == 0 and not source_changed else "failed", "exit_code": exit_code if not source_changed else 3, "finished_head": finished_head, "finished_input_digest": finished_digest, "finished_at": utc_now()})
        if source_changed:
            focus["error"] = "source changed while focused coverage was running"
        if focus["state"] == "passed":
            focuses = value["focuses"]
            assert isinstance(focuses, dict)
            for source in sources:
                focuses[source] = dict(focus)
        write_receipt(receipt, value)
        return int(focus["exit_code"])
