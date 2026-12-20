from pathlib import Path
import subprocess
import tempfile
import unittest


class FileTreeBoundaryTest(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.tree = self.root / "src/file_tree"
        self.tree.mkdir(parents=True)
        self.entry = self.tree.with_suffix(".rs")
        self.entry.write_text(
            '#[path = "file_tree_model.rs"]\nmod file_tree_model;\n'
            '#[path = "file_tree_types.rs"]\nmod file_tree_types;\n'
            '#[path = "file_tree/state_hit_render.rs"]\nmod state_hit_render;\n'
            '#[path = "file_tree/hit_action_state.rs"]\nmod hit_action_state;\n'
        )
        self.model = self.tree.parent / "file_tree_model.rs"
        self.model.write_text('fn tree_view() { TreeView::new("Files"); }\n')
        (self.tree.parent / "file_tree_types.rs").write_text("pub struct FileTree;\n")
        self.render = self.tree / "state_hit_render.rs"
        self.render.write_text("impl FileTree { fn render() { file_tree_model::tree_view(); } }\n")
        self.hit = self.tree / "hit_action_state.rs"
        self.hit.write_text(
            "impl FileTree { fn hit() { tree.hit_test(TreeViewHitTestInput {}); } }\n"
            "fn map() { use TreeViewAction::SelectNode; use TreeViewAction::ToggleNode; }\n"
        )

    def check_tree(self, failure=None):
        result = subprocess.run(
            ["bash", "-euc", 'source scripts/document-surface-boundary-functions.sh\n'
             'check_file_tree_facade_contract_for_root fixture "$1"', "bash", str(self.root)],
            capture_output=True, text=True,
        )
        if failure is None:
            self.assertEqual(result.returncode, 0, result.stderr)
        else:
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(failure, result.stderr)

    def test_follows_production_modules_only(self):
        (self.tree / "tests.rs").write_text("Row::new();\n")
        self.check_tree()
        self.render.write_text(self.render.read_text() + "Row::new();\n")
        self.check_tree("must stay a TreeView facade")

    def test_rejects_disconnected_implementation(self):
        self.entry.write_text(self.entry.read_text().replace("mod hit_action_state;", "// disconnected"))
        self.check_tree("hit_action_state")

    def test_rejects_missing_actions_even_when_found_in_tests(self):
        original = self.hit.read_text()
        (self.tree / "tests.rs").write_text(original)
        for token, message in [
            ("TreeViewAction::ToggleNode", "toggle action"),
            ("TreeViewAction::SelectNode", "selection action"),
            ("tree.hit_test", "delegate hit-test"),
        ]:
            with self.subTest(token=token):
                self.hit.write_text(original.replace(token, "other"))
                self.check_tree(message)

    def test_rejects_missing_tree_even_when_other_modules_contain_one(self):
        (self.root / "src/other.rs").write_text(self.model.read_text())
        self.model.write_text("fn tree_view() {}\n")
        self.check_tree("must build KUC TreeView")
