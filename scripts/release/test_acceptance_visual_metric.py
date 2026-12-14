import importlib.util
from contextlib import ExitStack
import pathlib
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

SCRIPT = pathlib.Path(__file__).with_name("assert-viewer-recovery-dod.py")
spec = importlib.util.spec_from_file_location("acceptance_dod", SCRIPT)
module = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = module
spec.loader.exec_module(module)


class TableVisualMetricTest(unittest.TestCase):
    @unittest.skipUnless(shutil.which("magick"), "ImageMagick is required")
    def test_opaque_alpha_does_not_change_table_metrics_and_blank_fails(self):
        magick = shutil.which("magick")
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            table = root / "target/acceptance/text-regression-crops/table-section.png"
            table.parent.mkdir(parents=True)
            with patch.object(module, "ROOT", root):
                subprocess.run([magick, "-size", "20x20", "gradient:#202020-#505050", "-alpha", "off", str(table)], check=True)
                rgb = subprocess.check_output(module.acceptance_visual_metric_command(magick, table), text=True)
                subprocess.run([magick, str(table), "-alpha", "on", str(table)], check=True)
                rgba = subprocess.check_output(module.acceptance_visual_metric_command(magick, table), text=True)
                self.assertEqual(rgb, rgba)
                subprocess.run([magick, "-size", "20x20", "xc:black", str(table)], check=True)
                parts = subprocess.check_output(module.acceptance_visual_metric_command(magick, table), text=True).split()
                observed = {"table": (int(parts[0]), float(parts[1]), float(parts[2]))}
                self.assertTrue(module.acceptance_artifact_visual_metric_errors_from_values(observed, {"table": (300, 0.05, 0.35, 0.01, 0.15)}))

    def test_release_requires_fresh_automated_evidence_not_new_human_confirmation(self):
        checks = (
            "missing_acceptance_artifact_files", "acceptance_source_integrity_errors",
            "acceptance_artifact_manifest_errors", "acceptance_artifact_png_errors",
            "acceptance_artifact_ppm_errors", "acceptance_artifact_visual_metric_errors",
            "acceptance_artifact_crop_content_errors", "acceptance_artifact_live_theme_errors",
            "acceptance_artifact_log_errors", "acceptance_artifact_scroll_performance_errors",
        )
        with ExitStack() as stack:
            for name in checks:
                stack.enter_context(patch.object(module, name, return_value=[]))
            source_freshness = stack.enter_context(patch.object(module, "acceptance_artifact_source_freshness_errors", return_value=[]))
            stack.enter_context(patch.object(module, "acceptance_artifact_freshness_errors", side_effect=AssertionError("human confirmation cannot gate release")))
            self.assertEqual(module.acceptance_artifact_file_errors("2020-01-01T00:00:00+00:00"), [])
            source_freshness.return_value = ["automated evidence predates source"]
            self.assertIn("automated evidence predates source", module.acceptance_artifact_file_errors("2020-01-01T00:00:00+00:00"))

    def test_release_acceptance_does_not_require_human_record(self):
        with patch.object(module, "acceptance_artifact_file_errors", return_value=[]) as artifacts:
            self.assertEqual(module.storybook_acceptance_errors("", require_human=False), [])
            artifacts.return_value = ["automated artifact is missing"]
            self.assertEqual(module.storybook_acceptance_errors("", require_human=False), ["automated artifact is missing"])


if __name__ == "__main__":
    unittest.main()
