import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[3]
RECIPES = {
    "storybook-clipboard-smoke": [],
    "storybook-clipboard-keyboard-smoke": [],
    "storybook-clipboard-drag-smoke": [],
    "storybook-selection-screenshot-smoke": ["kdv-storybook-selection-smoke.png"],
    "storybook-window-selection-screenshot-smoke": ["kdv-storybook-window-selection-smoke.png"],
    "storybook-window-hover-screenshot-smoke": [
        "kdv-storybook-window-hover-smoke.png",
        "kdv-storybook-window-hover-smoke-hover.png",
    ],
    "storybook-window-hover-wide-screenshot-smoke": [
        "kdv-storybook-window-hover-wide-smoke.png",
        "kdv-storybook-window-hover-wide-smoke-hover.png",
    ],
    "storybook-window-table-screenshot-smoke": [
        "kdv-storybook-window-table-smoke.png",
    ],
    "storybook-window-footnote-screenshot-smoke": [
        "kdv-storybook-window-footnote-smoke.png",
        "kdv-storybook-window-footnote-smoke-reference.png",
        "kdv-storybook-window-footnote-smoke-definition.png",
    ],
    "storybook-window-code-copy-screenshot-smoke": [
        "kdv-storybook-window-code-copy-smoke.png",
        "kdv-storybook-window-code-copy-smoke-hover.png",
        "kdv-storybook-window-code-copy-smoke-copied.png",
    ],
    "storybook-slideshow-screenshot-smoke": [
        f"kdv-storybook-slideshow-smoke{suffix}.png"
        for suffix in ("", "-mode", "-next", "-previous", "-close")
    ],
    "storybook-window-slideshow-screenshot-smoke": [
        f"kdv-storybook-window-slideshow-smoke{suffix}.png"
        for suffix in ("", "-mode", "-next", "-previous", "-close")
    ],
}


class ScreenshotFailurePropagationTest(unittest.TestCase):
    def test_existing_images_do_not_hide_failed_capture(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "Justfile").write_text(
                (ROOT / "Justfile").read_text(encoding="utf-8"), encoding="utf-8"
            )
            shutil.copytree(ROOT / "just", root / "just")
            (root / "Cargo.toml").write_text('[package]\nversion = "0.5.15"\n', encoding="utf-8")
            (root / "target").mkdir()
            (root / "scripts").mkdir()
            (root / "scripts" / "clipboard-read.sh").write_text(
                'printf "KDV settings Hover highlight katana/sample.md KatanA Rendering Regression Test fn main"\n',
                encoding="utf-8",
            )
            (root / "scripts" / "clipboard-write.sh").write_text("cat >/dev/null\n", encoding="utf-8")
            for files in RECIPES.values():
                for name in files:
                    (root / "target" / name).write_bytes(b"existing")
            for recipe in RECIPES:
                for command, expected in (("false", False), ("true", True)):
                    with self.subTest(recipe=recipe, command=command):
                        env = {**os.environ, "RTK": "", "CARGO": command}
                        result = subprocess.run(
                            ["just", "--justfile", str(root / "Justfile"), "--working-directory", str(root), recipe],
                            env=env,
                            stdout=subprocess.DEVNULL,
                            stderr=subprocess.DEVNULL,
                            check=False,
                        )
                        self.assertEqual(expected, result.returncode == 0)
                files = RECIPES[recipe]
                if len(files) > 1:
                    missing = root / "target" / files[0]
                    missing.unlink()
                    env = {**os.environ, "RTK": "", "CARGO": "true"}
                    result = subprocess.run(
                        ["just", "--justfile", str(root / "Justfile"), "--working-directory", str(root), recipe],
                        env=env,
                        stdout=subprocess.DEVNULL,
                        stderr=subprocess.DEVNULL,
                        check=False,
                    )
                    self.assertNotEqual(0, result.returncode, recipe)
                    missing.write_bytes(b"existing")


if __name__ == "__main__":
    unittest.main()
