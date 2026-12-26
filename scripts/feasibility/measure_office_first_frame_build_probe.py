from __future__ import annotations
import json
import subprocess
from pathlib import Path


def prepare_test_binary(cargo: str) -> tuple[Path, list[str]]:
    command = [
        cargo,
        "test",
        "-p",
        "katana-document-viewer",
        "--test",
        "multi_format_document_session_contract",
        "--locked",
        "--no-run",
        "--message-format=json",
    ]
    completed = subprocess.run(
        command,
        check=False,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    if completed.returncode != 0:
        raise RuntimeError(
            "failed to prepare the Office acceptance test binary:\n"
            + completed.stderr[-4000:]
        )
    for line in completed.stdout.splitlines():
        try:
            message = json.loads(line)
        except json.JSONDecodeError:
            continue
        target = message.get("target")
        executable = message.get("executable")
        if (
            message.get("reason") == "compiler-artifact"
            and isinstance(target, dict)
            and target.get("name") == "multi_format_document_session_contract"
            and isinstance(executable, str)
        ):
            path = Path(executable)
            if path.is_file():
                return path, command
    raise RuntimeError("Cargo did not report the Office acceptance test executable")


def build_test_command(test_binary: Path, test_name: str) -> list[str]:
    return [
        str(test_binary),
        test_name,
        "--ignored",
        "--nocapture",
        "--test-threads=1",
    ]
