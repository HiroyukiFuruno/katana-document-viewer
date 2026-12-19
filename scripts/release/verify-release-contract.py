#!/usr/bin/env python3
"""Verify the release contract declared by the active KDV OpenSpec target."""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

RELEASE_DIRECTORY = Path(__file__).resolve().parent
if str(RELEASE_DIRECTORY) not in sys.path:
    sys.path.insert(0, str(RELEASE_DIRECTORY))

from release_contract_config import *
from release_contract_dependencies import *
from justfile_source import effective_justfile_text
from release_contract_recipes import *
from release_contract_selftest import self_test
from release_contract_sources import *
from release_contract_target import *
from release_contract_validation import validate
from release_contract_workflows import *


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--target-version")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        print("release contract self-test passed")
        return 0
    if args.target_version is None:
        parser.error("--target-version is required unless --self-test is used")
    root = Path(__file__).resolve().parents[2]
    errors = validate(root, args.target_version)
    if errors:
        for error in errors:
            print(f"release contract: {error}")
        return 1
    print(f"release contract passed: {RELEASE_CONTRACT}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
