"""Give related local checks one disposable Cargo output until their last use."""
from __future__ import annotations

import argparse
import os
from pathlib import Path
import runpy
import sys
import tempfile
import time

from guard_build_cache_session import STAGE

HERE = Path(__file__).resolve().parent
OWNER = runpy.run_path(str(HERE / "rust-verify.py"))
SHELL_RECIPES = {"test", "workspace-test", "check", "lint", "ast-lint", "document-surface-boundary-check"}
LOCAL_RECIPES = SHELL_RECIPES | {"v8-runtime-check", "fmt-check", "storybook-entrypoint-check"}


def run(stage: str, command: list[str]) -> int:
    os.environ[STAGE] = stage
    receipt = Path("tmp/verification") / f"outputs-{time.time_ns()}-{os.getpid()}.json"
    return OWNER["verify"](command, Path(tempfile.gettempdir()).resolve(), receipt)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_subparsers(dest="mode", required=True)
    script = modes.add_parser("script")
    script.add_argument("recipe", choices=sorted(SHELL_RECIPES))
    script.add_argument("path")
    batch = modes.add_parser("batch")
    batch.add_argument("jobs", type=int)
    batch.add_argument("recipes")
    modes.add_parser("v8_runtime_link_contract")
    args = parser.parse_args()
    if args.mode == "script":
        # just の展開済みレシピを使い、呼び出し時の変数指定と dry-run の内容を維持する。
        return run(args.recipe, ["bash", "-euo", "pipefail", args.path])
    if args.mode == "v8_runtime_link_contract":
        return run("v8-runtime-check", [
            sys.executable, str(HERE / "guard-build-cache.py"), "--", "cargo", "test",
            "-p", "katana-document-viewer", "--test", "v8_runtime_link_contract",
            "--locked", "--", "--test-threads=1",
        ])
    recipes = args.recipes.split()
    if args.jobs < 1 or not recipes or not set(recipes) <= LOCAL_RECIPES:
        parser.error("expected a positive job count and local dev recipes only")
    return run("batch", ["just", f"JOBS={args.jobs}", *recipes])


if __name__ == "__main__":
    sys.exit(main())
