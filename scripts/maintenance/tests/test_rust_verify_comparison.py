"""比較値が異なる入力や未完の測定を混ぜないことを検査する。"""
import json
from pathlib import Path
import tempfile
import unittest

from scripts.maintenance.compare_verification import compare, LABELS


def store(path, rows):
    path.write_text("".join(json.dumps(row) + "\n" for row in rows), encoding="utf-8")


def record_run(folder, shared):
    folder.mkdir()
    target = folder / "target"
    invocations = []
    store(folder / "input.jsonl", [{"sources": "same", "jobs": 4}])
    store(folder / "matches.jsonl", [[] if shared else [{"bytes": 65536}]] * 2)
    stages = []
    for index, label in enumerate(LABELS):
        second = not shared and index > 0
        path = str(target / "independent" if second and index % 2 else target)
        invocations.append({
            "target": path, "build_dir": path, "owner_pid": 123,
            "package": "katana-document-viewer", "stage": "v8-runtime-check" if index % 2 else None,
        })
        stages.append({
            "label": label, "command": [label], "exit": 0, "seconds": 1,
            "target": path, "build_dir": path, "sampled_peak": 100000,
            "duplicate_count": int(second),
            "footprint": {
                "left": {"file_count": 1}, "right": {"file_count": int(second)},
                "min_duplicate_size": 65536, "total": {"effective_bytes": 131072 if second else 65536},
                "duplicate_bytes": 65536 if second else 0,
            },
        })
    store(folder / "stages.jsonl", stages)
    store(folder / "receipt.json", [{
        "target": str(target), "child_status": 0, "interrupted": 0, "owner_pid": 123,
        "reclaimed": True, "retained_bytes": 0, "invocations": invocations,
    }])
    return stages


class CompareRuns(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.before = Path(temporary.name) / "separate"
        self.after = Path(temporary.name) / "shared"
        record_run(self.before, False)
        self.stages = record_run(self.after, True)

    def test_peak_includes_finished_stages_and_samples(self):
        result = compare(self.before, self.after)
        self.assertEqual(result["separate"]["peak_observed_bytes"], 131072)
        self.assertEqual(result["shared"]["peak_observed_bytes"], 100000)
        self.assertEqual(result["separate"]["duplicate_bytes"], 65536)
        self.assertEqual(result["shared"]["duplicate_bytes"], 0)

    def test_mismatch_and_partial_runs_are_rejected(self):
        for key, value in [("exit", 1), ("command", ["other"]), ("build_dir", "other")]:
            with self.subTest(key=key):
                store(self.after / "stages.jsonl", [self.stages[0] | {key: value}, *self.stages[1:]])
                with self.assertRaises(ValueError):
                    compare(self.before, self.after)
        store(self.after / "stages.jsonl", self.stages[:2])
        with self.assertRaisesRegex(ValueError, "incomplete"):
            compare(self.before, self.after)

    def test_source_mismatch_and_retained_output_are_rejected(self):
        store(self.after / "input.jsonl", [{"sources": "changed", "jobs": 4}])
        with self.assertRaisesRegex(ValueError, "sources"):
            compare(self.before, self.after)
        (self.before / "target").mkdir()
        with self.assertRaisesRegex(ValueError, "cleanup"):
            compare(self.before, self.after)

    def test_requested_output_is_not_proof_of_effective_cargo_output(self):
        path = self.after / "receipt.json"
        receipt = json.loads(path.read_text())
        calls = receipt["invocations"]
        for key, value in [("owner_pid", 99), ("stage", None), ("target", "/other"), ("build_dir", "/other")]:
            with self.subTest(key=key):
                changed = [calls[0], calls[1] | {key: value}, *calls[2:]]
                store(path, [receipt | {"invocations": changed}])
                with self.assertRaisesRegex(ValueError, "Cargo"):
                    compare(self.before, self.after)
        store(path, [receipt | {"invocations": calls[:-1]}])
        with self.assertRaisesRegex(ValueError, "Cargo"):
            compare(self.before, self.after)
