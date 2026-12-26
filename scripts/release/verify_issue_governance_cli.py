from __future__ import annotations
import argparse
import json
import sys
from verify_issue_governance_self_test import self_test
from verify_issue_governance_rules import validate_push


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        print("issue governance self-test passed")
        return 0
    try:
        errors = validate_push()
    except (RuntimeError, ValueError, json.JSONDecodeError) as error:
        print(f"issue governance: {error}", file=sys.stderr)
        return 1
    if errors:
        for error in errors:
            print(f"issue governance: {error}", file=sys.stderr)
        return 1
    print("issue governance: passed")
    return 0
