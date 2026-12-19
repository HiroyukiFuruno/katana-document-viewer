"""Shared fixture setup for build-cache guard tests."""
import importlib.util
import os
from pathlib import Path
import unittest
from unittest.mock import patch


SCRIPT = Path(__file__).resolve().parents[1] / "guard-build-cache.py"
spec = importlib.util.spec_from_file_location("build_cache", SCRIPT)
cache = importlib.util.module_from_spec(spec)
assert spec.loader is not None
spec.loader.exec_module(cache)


class BuildCacheTestBase(unittest.TestCase):
    def setUp(self):
        environment = os.environ.copy()
        git_options = subprocess_check_output(["git", "rev-parse", "--local-env-vars"], text=True).splitlines()
        for name in (*git_options, "CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "CARGO_BUILD_BUILD_DIR"):
            environment.pop(name, None)
        isolation = patch.dict(os.environ, environment, clear=True)
        isolation.start()
        self.addCleanup(isolation.stop)


def subprocess_check_output(command, **kwargs):
    import subprocess
    return subprocess.check_output(command, **kwargs)
