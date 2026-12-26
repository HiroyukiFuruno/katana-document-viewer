"""Shared fixture setup for build-cache guard tests."""
import sys
import os
from pathlib import Path
import unittest
from unittest.mock import patch


SCRIPT = Path(__file__).resolve().parents[1] / "guard-build-cache.py"
if str(SCRIPT.parent) not in sys.path:
    sys.path.insert(0, str(SCRIPT.parent))

import guard_build_cache_cli as cache

__all__ = ["BuildCacheTestBase", "SCRIPT", "cache"]


class BuildCacheTestBase(unittest.TestCase):
    def write_guard(self, entry: Path, limit: int) -> None:
        entry.write_bytes(SCRIPT.read_bytes())
        for source in SCRIPT.parent.glob("guard_build_cache_*.py"):
            code = source.read_text(encoding="utf-8")
            if source.name == "guard_build_cache_common.py":
                self.assertIn("MAX_BYTES = 40 * 1024**3", code)
                code = code.replace("MAX_BYTES = 40 * 1024**3", f"MAX_BYTES = {limit}")
            (entry.parent / source.name).write_text(code, encoding="utf-8")

    def setUp(self):
        environment = os.environ.copy()
        git_options = subprocess_check_output(["git", "rev-parse", "--local-env-vars"], text=True).splitlines()
        for name in (*git_options, "CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "CARGO_BUILD_BUILD_DIR",
                     "KDV_RUST_VERIFY_OWNER", "KDV_RUST_VERIFY_TRACE", "KDV_RUST_VERIFY_STAGE"):
            environment.pop(name, None)
        isolation = patch.dict(os.environ, environment, clear=True)
        isolation.start()
        self.addCleanup(isolation.stop)


def subprocess_check_output(command, **kwargs):
    import subprocess
    return subprocess.check_output(command, **kwargs)
