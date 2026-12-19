from __future__ import annotations

import shutil
import tempfile
import unittest
from pathlib import Path

from scripts.release.release_contract_source_graph import canonical_paths


class ReleaseContractSourceGraphTest(unittest.TestCase):
    def test_repository_graph_is_canonical(self):
        paths = canonical_paths(Path(__file__).resolve().parents[2])
        self.assertIn("scripts/release/release_contract_config.py", paths)
        self.assertIn("scripts/release/release_contract_validation.py", paths)

    def test_package_and_bare_imports_are_tracked(self):
        root = self.fixture("from scripts.release.release_contract_a import *\n")
        write(root, "release_contract_a.py", "from release_contract_b import *\n")
        write(root, "release_contract_b.py", "")
        self.assertEqual(
            canonical_paths(root),
            ["scripts/release/release_contract_a.py", "scripts/release/release_contract_b.py"],
        )

    def test_package_member_import_is_tracked(self):
        root = self.fixture("from scripts.release import release_contract_a\n")
        write(root, "release_contract_a.py", "")
        self.assertEqual(canonical_paths(root), ["scripts/release/release_contract_a.py"])

    def test_comments_and_unused_files_are_not_reachable(self):
        root = self.fixture("# from release_contract_unused import *\n")
        write(root, "release_contract_unused.py", "")
        self.assertEqual(canonical_paths(root), [])

    def test_missing_dynamic_and_conditional_imports_fail_closed(self):
        root = self.fixture("from release_contract_missing import *\n")
        self.assert_fails(root, "missing")
        root = self.fixture("import importlib\nimportlib.import_module('release_contract_a')\n")
        self.assert_fails(root, "dynamic")
        root = self.fixture("if False:\n    from release_contract_a import *\n")
        write(root, "release_contract_a.py", "")
        self.assert_fails(root, "conditional")

    def test_fallback_mismatch_and_match_import_fail_closed(self):
        root = self.fixture(
            "try:\n    from release_contract_a import *\nexcept ModuleNotFoundError:\n    from release_contract_b import *\n"
        )
        write(root, "release_contract_a.py", "")
        write(root, "release_contract_b.py", "")
        self.assert_fails(root, "fallback")
        root = self.fixture("match value:\n    case _:\n        from release_contract_a import *\n")
        write(root, "release_contract_a.py", "")
        self.assert_fails(root, "unsupported")

    @unittest.skipUnless(hasattr(__import__("os"), "symlink"), "symlink support is required")
    def test_external_symlink_fails_closed(self):
        root = self.fixture("from release_contract_a import *\n")
        outside = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, outside)
        target = outside / "release_contract_a.py"
        target.write_text("")
        (root / "scripts/release/release_contract_a.py").symlink_to(target)
        self.assert_fails(root, "escapes")

    def assert_fails(self, root: Path, text: str):
        with self.assertRaisesRegex(ValueError, text):
            canonical_paths(root)

    def fixture(self, entrypoint: str) -> Path:
        root = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, root)
        release = root / "scripts/release"
        release.mkdir(parents=True)
        (release / "verify-release-contract.py").write_text(entrypoint)
        return root


def write(root: Path, name: str, source: str) -> None:
    (root / "scripts/release" / name).write_text(source)


if __name__ == "__main__":
    unittest.main()
