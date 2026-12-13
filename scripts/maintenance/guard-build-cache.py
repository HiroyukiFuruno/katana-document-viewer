#!/usr/bin/env python3
"""Run Cargo without removing build output used by other processes."""

import subprocess
import sys

def run(command: list[str]) -> int:
    # Cargo を直接起動するプロセスもあるため、使用中でないことを保証できない。
    return subprocess.call(command)


def main() -> int:
    command = sys.argv[1:]
    if command[:1] == ["--"]:
        command = command[1:]
    return run(command)


if __name__ == "__main__":
    raise SystemExit(main())
