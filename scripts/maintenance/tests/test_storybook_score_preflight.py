import os
from pathlib import Path
import subprocess
import unittest


ROOT = Path(__file__).resolve().parents[3]


class StorybookScorePreflightTest(unittest.TestCase):
    def test_preflight_is_the_formal_acceptance_score_command(self):
        env = os.environ.copy()
        env.pop("RUSTFLAGS", None)
        def just(*args):
            return subprocess.run(["just", *args], cwd=ROOT, env=env, capture_output=True, text=True, check=True)
        acceptance = just("--dry-run", "storybook-acceptance-artifact")
        self.assertIn("just storybook-reference-score-artifact", acceptance.stdout + acceptance.stderr)
        preflight = just("--dry-run", "storybook-reference-score-artifact")
        command = preflight.stdout + preflight.stderr
        self.assertIn("KDV_STORYBOOK_PREVIEW_CROP_DUMP_DIR=", command)
        self.assertIn("storybook_score_visual_uses_katana_", command)
        self.assertEqual(just("--evaluate", "RUSTFLAGS").stdout.strip(), "-D warnings")


if __name__ == "__main__":
    unittest.main()
