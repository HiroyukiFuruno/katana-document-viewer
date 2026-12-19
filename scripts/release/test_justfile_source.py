from __future__ import annotations

import tempfile
import unittest
from pathlib import Path

from scripts.release.justfile_source import effective_justfile_sources, effective_justfile_text


class JustfileSourceTests(unittest.TestCase):
    def test_expands_nested_imports_in_source_order(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "just").mkdir()
            (root / "Justfile").write_text("one:\n    echo one\n\nimport 'just/two.just'\n", encoding="utf-8")
            (root / "just/two.just").write_text("import 'three.just'\n\ntwo:\n    echo two\n", encoding="utf-8")
            (root / "just/three.just").write_text("three:\n    echo three\n", encoding="utf-8")
            self.assertEqual(
                effective_justfile_text(root / "Justfile"),
                "one:\n    echo one\n\nthree:\n    echo three\n\ntwo:\n    echo two\n",
            )
            self.assertEqual(
                effective_justfile_sources(root / "Justfile"),
                tuple(
                    path.resolve()
                    for path in (root / "Justfile", root / "just/two.just", root / "just/three.just")
                ),
            )

    def test_rejects_missing_and_cyclic_imports(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            justfile = root / "Justfile"
            justfile.write_text("import 'missing.just'\n", encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "missing"):
                effective_justfile_text(justfile)
            (root / "missing.just").write_text("import 'Justfile'\n", encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "cycle"):
                effective_justfile_text(justfile)

    def test_rejects_nonlocal_and_unsupported_directives(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            justfile = root / "Justfile"
            for source, expected in (
                ("import '../outside.just'\n", "escapes repository"),
                ("import? 'optional.just'\n", "unsupported"),
                ("mod nested 'nested.just'\n", "unsupported"),
            ):
                justfile.write_text(source, encoding="utf-8")
                with self.subTest(source=source), self.assertRaisesRegex(ValueError, expected):
                    effective_justfile_text(justfile)


if __name__ == "__main__":
    unittest.main()
