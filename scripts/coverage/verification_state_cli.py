from __future__ import annotations
import argparse
import json
import subprocess
import sys
from pathlib import Path
from verification_state_admission import admission_errors
from verification_state_admission import coverage_start_errors
from verification_state_identity import load_receipt
from verification_state_execution import run_stage
from verification_state_focus_execution import run_focus


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, default=Path.cwd())
    parser.add_argument("--receipt", type=Path, required=True)
    subparsers = parser.add_subparsers(dest="action", required=True)
    admit = subparsers.add_parser("admit")
    admit.add_argument("--require", action="append", default=[])
    admit.add_argument("--coverage-start", action="store_true")
    run = subparsers.add_parser("run")
    run.add_argument("--stage", required=True)
    focus = subparsers.add_parser("focus")
    focus.add_argument("arguments", nargs=argparse.REMAINDER)
    subparsers.add_parser("show")
    args = parser.parse_args()
    repo = args.repo.resolve()
    receipt = (args.receipt if args.receipt.is_absolute() else repo / args.receipt).resolve()
    try:
        if args.action == "admit":
            if args.coverage_start and args.require:
                raise ValueError("--coverage-start cannot be combined with --require")
            errors = coverage_start_errors(repo, receipt) if args.coverage_start else admission_errors(repo, receipt, args.require)
            if errors:
                raise ValueError("; ".join(errors))
            print("verification admission passed")
            return 0
        if args.action == "show":
            print(json.dumps(load_receipt(repo, receipt), indent=2, sort_keys=True))
            return 0
        if args.action == "focus":
            arguments = list(args.arguments)
            if arguments[:1] == ["--"]:
                arguments = arguments[1:]
            return run_focus(repo, receipt, arguments)
        return run_stage(repo, receipt, args.stage)
    except (OSError, subprocess.CalledProcessError, ValueError) as error:
        print(f"verification admission failed: {error}", file=sys.stderr)
        return 2
