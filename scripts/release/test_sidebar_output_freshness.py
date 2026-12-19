import json
from pathlib import Path
import tempfile
import unittest

from scripts.release.collect_sidebar_diagnostics import append_record, output_record


class SidebarOutputFreshness(unittest.TestCase):
    def test_every_output_must_be_rewritten_even_after_a_successful_exit(self):
        with tempfile.TemporaryDirectory() as root:
            directory = Path(root)
            receipt = directory / "diagnostic.json"
            paths = [directory / f"sidebar{suffix}.png" for suffix in
                     ("", "-file-hover", "-file-click", "-settings-hover", "-settings-click")]

            def record(phase, status=0):
                append_record(receipt, {"phase": phase, "exit_status": status,
                                        "outputs": [output_record(path) for path in paths]})

            def rewrite(path):
                replacement = path.with_suffix(".new")
                replacement.write_bytes(b"same capture")
                replacement.replace(path)

            for path in paths:
                rewrite(path)
            for stale in paths:
                with self.subTest(path=stale):
                    record("preflight")
                    for path in paths:
                        if path != stale:
                            rewrite(path)
                    with self.assertRaisesRegex(ValueError, "not refreshed"):
                        record("exit")
                    event = json.loads(receipt.read_text())["events"][-1]
                    self.assertEqual(event["missing_or_stale_outputs"], [str(stale.resolve())])
            record("preflight")
            for path in paths:
                rewrite(path)
            record("exit")
            record("preflight")
            record("exit", 23)
            self.assertEqual(json.loads(receipt.read_text())["events"][-1]["exit_status"], 23)
