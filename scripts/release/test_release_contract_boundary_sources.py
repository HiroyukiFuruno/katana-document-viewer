from __future__ import annotations

import tempfile
import unittest
from pathlib import Path

from scripts.release.release_contract_boundary_sources import source_text


class BoundarySourcesTest(unittest.TestCase):
    def test_reads_only_entrypoint_sources(self):
        root = self.fixture('source "$script_dir/document-surface-boundary-a.sh"\n')
        self.write(root, "document-surface-boundary-a.sh", "resolver katana-ui-core\n")
        self.write(root, "document-surface-boundary-unused.sh", "must not appear\n")
        result = source_text(root)
        self.assertIn("resolver katana-ui-core", result)
        self.assertNotIn("must not appear", result)

    def test_ignores_comments_and_rejects_unresolved_source(self):
        root = self.fixture('# source "$script_dir/document-surface-boundary-a.sh"\n')
        self.write(root, "document-surface-boundary-a.sh", "comment source must not load\n")
        self.assertNotIn("comment source must not load", source_text(root))
        root = self.fixture('source "$other_dir/document-surface-boundary-a.sh"\n')
        with self.assertRaisesRegex(ValueError, "unsupported"):
            source_text(root)

    def test_rejects_missing_and_escape_sources(self):
        root = self.fixture('source "$script_dir/document-surface-boundary-a.sh"\n')
        with self.assertRaisesRegex(ValueError, "missing"):
            source_text(root)
        root = self.fixture('source "$script_dir/../outside.sh"\n')
        with self.assertRaisesRegex(ValueError, "unsupported"):
            source_text(root)

    def test_ignores_source_text_inside_heredoc(self):
        root = self.fixture("python3 <<'PY'\nsource bad\nPY\n")
        self.assertIn("source bad", source_text(root))

    def fixture(self, entrypoint: str) -> Path:
        root = Path(tempfile.mkdtemp())
        self.addCleanup(lambda: __import__("shutil").rmtree(root))
        scripts = root / "scripts"
        scripts.mkdir()
        (scripts / "document-surface-boundary-check.sh").write_text(entrypoint)
        return root

    @staticmethod
    def write(root: Path, name: str, text: str) -> None:
        (root / "scripts" / name).write_text(text)


if __name__ == "__main__":
    unittest.main()
