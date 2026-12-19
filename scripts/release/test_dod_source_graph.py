from __future__ import annotations

import tempfile
import unittest
import shutil
from pathlib import Path

from scripts.release.dod_source_graph import canonical_paths


class DodSourceGraphTest(unittest.TestCase):
    def test_repository_graph_is_canonical(self):
        paths = canonical_paths(Path(__file__).resolve().parents[2])
        self.assertIn("scripts/release/dod_config_core.py", paths)
        self.assertIn("scripts/release/dod_artifact_freshness.py", paths)

    def test_package_and_fallback_imports_are_both_tracked(self):
        root = self.fixture("""try:
    from scripts.release.dod_a import *
except ModuleNotFoundError:
    from dod_a import *
""", ["dod_config_core.py", "dod_a.py"])
        self.assertEqual(
            canonical_paths(root),
            ["scripts/release/dod_a.py", "scripts/release/dod_config_core.py"],
        )

    def test_import_statement_form_is_tracked(self):
        root = self.fixture("import scripts.release.dod_a as gate\n", ["dod_config_core.py", "dod_a.py"])
        self.assertIn("scripts/release/dod_a.py", canonical_paths(root))

    def test_unregistered_reachable_module_fails(self):
        root = self.fixture("from scripts.release.dod_a import *\n", ["dod_config_core.py"])
        self.assert_fails(root, "missing")

    def test_registered_unreachable_module_fails(self):
        root = self.fixture("", ["dod_config_core.py", "dod_a.py"])
        self.assert_fails(root, "unreachable")

    def test_comments_are_not_imports_or_manifest_entries(self):
        root = self.fixture(
            "# from scripts.release.dod_a import *\nx = 'from scripts.release.dod_a import *'\n",
            ["dod_config_core.py"],
        )
        config = root / "scripts/release/dod_config_core.py"
        config.write_text(
            config.read_text()
            + '# ROOT / "scripts/release/dod_a.py"\nx = "ROOT / scripts/release/dod_a.py"\n'
        )
        self.assertEqual(canonical_paths(root), ["scripts/release/dod_config_core.py"])

    def test_conditional_and_dynamic_imports_fail_closed(self):
        root = self.fixture("if False:\n    from scripts.release.dod_a import *\n", ["dod_config_core.py", "dod_a.py"])
        self.assert_fails(root, "conditional")
        root = self.fixture("import importlib\nimportlib.import_module('scripts.release.dod_a')\n", ["dod_config_core.py"])
        self.assert_fails(root, "dynamic")

    def test_deferred_and_with_imports_fail_closed(self):
        for source in (
            "def load():\n    from scripts.release.dod_a import *\n",
            "class Load:\n    from scripts.release.dod_a import *\n",
            "with context:\n    from scripts.release.dod_a import *\n",
        ):
            root = self.fixture(source, ["dod_config_core.py", "dod_a.py"])
            self.assert_fails(root, "unsupported")

    def test_manifest_redefinition_and_fallback_mismatch_fail_closed(self):
        root = self.fixture("", ["dod_config_core.py"])
        config = root / "scripts/release/dod_config_core.py"
        config.write_text(config.read_text() + "DOD_SUPPORT_MODULE_SOURCES = ()\n")
        self.assert_fails(root, "exactly once")
        root = self.fixture(
            "try:\n    from scripts.release.dod_a import *\nexcept ModuleNotFoundError:\n    from dod_b import *\n",
            ["dod_config_core.py", "dod_a.py", "dod_b.py"],
        )
        self.assert_fails(root, "fallback")

    def test_missing_duplicate_and_external_manifest_entries_fail(self):
        root = self.fixture("", ["dod_config_core.py", "dod_missing.py"], create_modules=False)
        self.assert_fails(root, "missing")
        root = self.fixture("", ["dod_config_core.py", "dod_config_core.py"])
        self.assert_fails(root, "duplicate")
        root = self.fixture("", ["../../../outside.py"])
        self.assert_fails(root, "non-normal")

    def test_non_normal_manifest_entries_fail_before_resolution(self):
        for entry in ("../release/dod_a.py", "//dod_a.py"):
            root = self.fixture("", ["dod_config_core.py", "dod_a.py", entry])
            self.assert_fails(root, "non-normal")
        for raw in ('r"scripts/release/..\\release\\dod_a.py"', '"C:/dod_a.py"'):
            root = self.fixture("", ["dod_config_core.py"])
            (root / "scripts/release/dod_config_core.py").write_text(
                f"DOD_CONFIGURATION_SOURCES = (ROOT / {raw},)\nDOD_SUPPORT_MODULE_SOURCES = ()\n"
            )
            self.assert_fails(root, "non-normal")

    def test_match_import_is_an_unsupported_syntax(self):
        root = self.fixture(
            "match value:\n    case _:\n        from scripts.release.dod_a import *\n",
            ["dod_config_core.py", "dod_a.py"],
        )
        self.assert_fails(root, "unsupported")

    def assert_fails(self, root: Path, text: str):
        with self.assertRaisesRegex(ValueError, text):
            canonical_paths(root)

    def fixture(self, *args, **kwargs) -> Path:
        root = fixture(*args, **kwargs)
        self.addCleanup(shutil.rmtree, root)
        return root


def fixture(entrypoint: str, modules: list[str], *, create_modules: bool = True) -> Path:
    directory = Path(tempfile.mkdtemp())
    release = directory / "scripts/release"
    release.mkdir(parents=True)
    (release / "assert-viewer-recovery-dod.py").write_text(
        "from scripts.release.dod_config_core import *\n" + entrypoint
    )
    rows = "\n".join(f'    ROOT / "scripts/release/{name}",' for name in modules)
    (release / "dod_config_core.py").write_text(
        "DOD_CONFIGURATION_SOURCES = (\n" + rows + "\n)\nDOD_SUPPORT_MODULE_SOURCES = ()\n"
    )
    if create_modules:
        for name in set(modules):
            if name.startswith("dod_") and name != "dod_config_core.py":
                (release / name).write_text("")
    return directory


if __name__ == "__main__":
    unittest.main()
