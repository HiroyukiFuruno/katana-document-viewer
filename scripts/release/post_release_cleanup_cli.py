from __future__ import annotations
import argparse
import json
import sys
from post_release_cleanup_cleanup_decisions import default_branch, published_release
from post_release_cleanup_cleanup_operations import local_cleanup, remote_cleanup


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", required=False)
    parser.add_argument("--version", required=False)
    parser.add_argument("--scope", choices=("local", "remote"), required=False)
    parser.add_argument("--branch", required=False)
    parser.add_argument("--apply", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        # 診断テストからも同じ CLI を呼ぶため、通常の起動時にはテスト側へ依存させない。
        from post_release_cleanup_self_tests import self_test

        self_test()
        print("post-release cleanup self-test passed")
        return 0
    if not args.repo or not args.version or not args.scope:
        parser.error("--repo, --version, and --scope are required unless --self-test is used")
    if args.scope == "remote" and not args.branch:
        parser.error("--branch is required for remote cleanup")
    try:
        errors = published_release(args.repo, args.version)
        if errors:
            for error in errors:
                print(f"post-release cleanup: {error}", file=sys.stderr)
            return 1
        default = default_branch(args.repo)
        return (
            remote_cleanup(default, args.branch, args.apply)
            if args.scope == "remote"
            else local_cleanup(default, args.apply)
        )
    except (RuntimeError, ValueError, json.JSONDecodeError) as error:
        print(f"post-release cleanup: {error}", file=sys.stderr)
        return 1
