from __future__ import annotations

import importlib.util
import json
import io
from unittest.mock import patch
from pathlib import Path
import tempfile
import unittest

import first_frame_evidence as evidence

spec = importlib.util.spec_from_file_location("measure", Path(__file__).with_name("measure-docx-first-frame.py"))
measure = importlib.util.module_from_spec(spec)
spec.loader.exec_module(measure)


class MeasureTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.worker = self.root / "worker with spaces"
        self.worker.write_bytes(b"test worker")

    def test_direct_requires_valid_worker_revision_and_ordered_stages(self):
        stages = [f"issue65 stage={stage} status=ok elapsed_ms=1 source_revision=v1"
                  for stage in evidence.STAGES]
        selected = f"issue65 stage=worker_config executable={self.worker}"
        rows = [selected, *stages]
        parsed = evidence.direct_times("\n".join(rows), self.worker, "v1")
        self.assertEqual(tuple(parsed), evidence.STAGES)
        for invalid in [rows[:-1], rows[1:], rows + [stages[0]], [selected, *reversed(stages)]]:
            with self.assertRaises(ValueError):
                evidence.direct_times("\n".join(invalid), self.worker, "v1")
        with self.assertRaises(ValueError):
            evidence.direct_times("\n".join(rows), self.worker, "wrong")

    def test_cargo_artifact_selection(self):
        messages = []
        for name in (evidence.WORKER, evidence.CACHE, evidence.DIRECT):
            worker = name == evidence.WORKER
            messages.append(json.dumps({
                "reason": "compiler-artifact", "executable": str(self.worker),
                "target": {"kind": ["bin" if worker else "test"], "name": name},
                "profile": {"test": not worker},
            }))
        self.assertEqual(len(evidence.artifacts("\n".join(messages))), 3)
        for invalid in (messages[:-1], messages + messages, [s.replace("compiler-artifact", "skip") for s in messages]):
            with self.assertRaises(ValueError):
                evidence.artifacts("\n".join(invalid))

    def test_measure_rejects_existing_output_and_empty_run(self):
        with self.assertRaisesRegex(ValueError, "overwrite"):
            measure.measure(self.worker, 1, "cargo", 0)
        with self.assertRaisesRegex(ValueError, "counts"):
            measure.measure(self.root / "result", 0, "cargo", 0)

    def test_replaced_worker_with_identical_bytes_is_rejected(self):
        before = evidence.identity(self.worker)
        other = self.root / "replacement"
        other.write_bytes(self.worker.read_bytes())
        other.replace(self.worker)
        self.assertEqual(before["sha256"], evidence.digest(self.worker))
        with self.assertRaisesRegex(ValueError, "identity changed"):
            measure.verify_inputs({"worker": self.worker}, {"worker": before})

    def test_same_inode_with_changed_content_is_rejected(self):
        before = evidence.identity(self.worker)
        self.worker.write_bytes(b"changed")
        with self.assertRaisesRegex(ValueError, "identity changed"):
            measure.verify_inputs({"worker": self.worker}, {"worker": before})

    def test_trace_requires_actual_work_on_miss_and_no_repeated_work_on_hit(self):
        def trace(*stages):
            return "\n".join(f"[KDV_TRACE] stage={stage} elapsed_ms=1 unix_ms=2" for stage in stages)

        pdf = trace("pdf.decode", "pdf.rasterize")
        self.assertIn("pdf.rasterize", evidence.trace_times(pdf, "pdf", False))
        docx = pdf + "\n" + trace("office.conversion", "office.worker_wait", "office.parse_layout")
        self.assertIn("office.conversion", evidence.trace_times(docx, "docx", False))
        with self.assertRaisesRegex(ValueError, "missing"):
            evidence.trace_times(pdf, "docx", False)
        with self.assertRaisesRegex(ValueError, "repeated"):
            evidence.trace_times(docx, "docx", True)
        self.assertEqual({"pdf.decode": [1]}, evidence.trace_times(trace("pdf.decode"), "docx", True))

        for stage in ("office.worker_wait", "office.worker_spawn", "office.parse_layout"):
            with self.assertRaisesRegex(ValueError, "repeated"):
                evidence.trace_times(trace("pdf.decode", stage), "docx", True)
        with self.assertRaisesRegex(ValueError, "duration"):
            evidence.trace_times(trace("pdf.decode").replace("elapsed_ms=1", "elapsed_ms=-1"), "pdf", True)

    def test_worker_entry_offsets_require_matched_events_and_preserve_sign(self):
        spawn = "[KDV_TRACE] stage=office.worker_spawn elapsed_ms=2 unix_ms="
        entry = "[KDV_TRACE] stage=office.process_entry worker=office unix_ms="
        rows = [spawn + "100", entry + "111", entry + "199", spawn + "200"]
        self.assertEqual(evidence.worker_entry_offsets("\n".join(rows)), [11, -1])
        for invalid in ([], rows[:-1], rows + [spawn + "unavailable"]):
            with self.assertRaises(ValueError):
                evidence.worker_entry_offsets("\n".join(invalid))

    def test_debug_trials_are_excluded_and_progress_survives_later_failure(self):
        report = {"runs": [], "diagnostics": []}
        def sample(_paths, fresh, trace):
            if fresh:
                raise ValueError("interrupted")
            return {"trace": trace}
        checkpoint = io.StringIO()
        with patch.object(measure, "trial", side_effect=sample), self.assertRaisesRegex(ValueError, "interrupted"):
            measure.collect({}, {}, report, 2, 1, checkpoint)
        self.assertEqual(report["runs"], [{"trace": False}] * 2)
        self.assertEqual(report["diagnostics"], [{"trace": True}])
        self.assertEqual(len(checkpoint.getvalue().splitlines()), 3)

    def test_cache_modes_and_frame_timing_must_agree(self):
        template = ("KDV_CACHE_MEASURE format=pdf mode={} expected_hit={} "
                    "acquire_seconds=0.1 first_frame_seconds=0.2 cycle_seconds=0.3")
        output = template.format("process_open", "false") + "\n" + template.format("warm_reopen", "true")
        self.assertEqual(len(evidence.cache_times(output, "pdf", False)), 2)
        for bad in (output.replace("0.2", "nan"), output.replace("0.2", "0.9"), output.replace("false", "true")):
            with self.assertRaises(ValueError):
                evidence.cache_times(bad, "pdf", False)


if __name__ == "__main__":
    unittest.main()
