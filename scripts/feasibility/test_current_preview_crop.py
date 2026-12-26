#!/usr/bin/env python3
"""Current preview crop provenance and CLI tests."""
from __future__ import annotations
import unittest
import sys
from pathlib import Path

_TEST_DIR = str(Path(__file__).resolve().parent)
if _TEST_DIR not in sys.path:
    sys.path.insert(0, _TEST_DIR)

from test_current_preview_crop_manifest_tests import CurrentPreviewCropManifestTests
from test_current_preview_crop_cli_tests import CurrentPreviewCropCliTests
from test_current_preview_crop_support import write_native_fixture

# Storybook の Rust 検査と CLI が使う入口をここに集約する。
__all__ = ["run_self_tests", "write_native_fixture"]
TEST_CLASSES = [CurrentPreviewCropManifestTests, CurrentPreviewCropCliTests]


def run_self_tests() -> int:
    suite = unittest.TestSuite()
    for test_class in TEST_CLASSES:
        suite.addTests(unittest.defaultTestLoader.loadTestsFromTestCase(test_class))
    result = unittest.TextTestRunner(verbosity=2).run(suite)
    return 0 if result.wasSuccessful() else 1

if __name__ == "__main__":
    raise SystemExit(run_self_tests())
