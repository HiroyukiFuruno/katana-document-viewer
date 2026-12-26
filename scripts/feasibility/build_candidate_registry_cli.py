from __future__ import annotations
import argparse
import json
import sys
import tarfile
from pathlib import Path
from build_candidate_registry_input_validation import RegistryError, validate_loopback_url
from build_candidate_registry_registry_builder import build_registry, resolve_crate_path
from build_candidate_registry_self_test import self_test


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("crate", nargs="?", type=Path, help="path to one cargo package archive")
    parser.add_argument("output", nargs="?", type=Path, help="absolute output directory")
    parser.add_argument("--name", help="package name; otherwise read normalized Cargo.toml")
    parser.add_argument("--version", help="package version; otherwise read normalized Cargo.toml")
    parser.add_argument("--host", help="must be 127.0.0.1 when supplied")
    parser.add_argument("--port", type=int, default=39001, help="loopback server port used in generated URLs")
    parser.add_argument("--base-url", help="must be http://127.0.0.1:<port> when supplied")
    parser.add_argument("--self-test", action="store_true", help="build and verify a synthetic crate")
    return parser.parse_args()


def main() -> int:
    args = parse_args()
    try:
        if args.self_test:
            self_test()
            return 0
        if args.crate is None or args.output is None:
            raise RegistryError("crate and output are required unless --self-test is used")
        if not 1 <= args.port <= 65535:
            raise RegistryError(f"invalid port: {args.port}")
        if args.host is not None and args.host != "127.0.0.1":
            raise RegistryError("host must be exactly 127.0.0.1")
        base_url = args.base_url or f"http://127.0.0.1:{args.port}"
        validate_loopback_url(base_url, args.port)
        if args.output.is_symlink():
            raise RegistryError("output directory must not be a symlink")
        crate = resolve_crate_path(args.crate)
        evidence = build_registry(crate, args.output.resolve(), args.name, args.version, base_url)
        print(json.dumps(evidence, indent=2, sort_keys=True))
        return 0
    except (OSError, RegistryError, tarfile.TarError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 2
