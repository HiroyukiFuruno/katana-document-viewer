import os
from pathlib import Path
import subprocess
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[3]
RECIPES = {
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
}


class ScreenshotFailurePropagationTest(unittest.TestCase):
    def test_existing_images_do_not_hide_failed_capture(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "Justfile").write_text((ROOT / "Justfile").read_text())
            (root / "Cargo.toml").write_text('[package]\nversion = "0.5.15"\n')
            (root / "target").mkdir()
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


if __name__ == "__main__":
    unittest.main()
