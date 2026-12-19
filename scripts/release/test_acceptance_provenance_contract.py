from __future__ import annotations

import json
import os
import tempfile
import time
import unittest
from unittest.mock import patch
from pathlib import Path


import scripts.release.acceptance_provenance_contract as contract


class ContractTests(unittest.TestCase):
    def test_source_and_artifact_sets_reject_missing_and_extra(self) -> None:
        self.assertEqual(contract.paths_from_records([{"path": "/a"}], "source"), {"/a"})
        with self.assertRaises(ValueError):
            contract.paths_from_records([], "source")
        with self.assertRaises(ValueError):
            contract.paths_from_records([{"path": "/a"}, {"path": "/a"}], "source")

    def test_production_source_set_includes_provenance_harnesses(self) -> None:
        paths = {path.resolve() for path in contract.production_source_set()}
        self.assertTrue(set(path.resolve() for path in contract.SELF_SOURCES) <= paths)
        self.assertTrue(
            set((contract.ROOT / "just").glob("*.just")) <= paths
        )
        self.assertTrue(any(path.suffix == ".rs" for path in paths))
        tracked = {path.relative_to(contract.ROOT).as_posix() for path in contract.tracked_files(contract.ROOT)}
        self.assertIn("crates/katana-document-viewer/Cargo.toml", tracked)
        self.assertIn("tools/kdv-storybook/Cargo.toml", tracked)
        self.assertIn("scripts/release/generate-storybook-acceptance-artifact.sh", tracked)
        self.assertIn("scripts/maintenance/cargo-guard", tracked)
        capture_helpers = {
            "storybook-acceptance-setup.sh",
            "storybook-acceptance-validators.sh",
            "storybook-acceptance-generate.sh",
            "storybook-acceptance-crops.sh",
            "storybook-acceptance-manifest.sh",
        }
        for name in capture_helpers:
            self.assertIn((contract.ROOT / "scripts/release" / name).resolve(), paths)

    def test_artifact_arguments_default_to_required_and_explicit_values_are_kept(self) -> None:
        required = [Path("/required/a"), Path("/required/b")]
        self.assertEqual(contract.resolve_artifact_args(None, required), [str(path) for path in required])
        self.assertEqual(contract.resolve_artifact_args(["/explicit"], required), ["/explicit"])

    def test_cli_end_to_end_allows_non_image_binary_and_rejects_binary_replacement(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source, binary, image, receipt = (root / name for name in ("source", "worker", "image.png", "receipt.json"))
            source.write_bytes(b"source")
            binary.write_bytes(b"old")
            image.write_bytes(b"old image")
            with patch.object(contract, "production_source_set", return_value=[source]), patch.object(
                contract, "production_artifact_set", return_value=[image]
            ):
                self.assertEqual(contract.main(["begin", "--receipt", str(receipt), "--binary", str(binary)]), 0)
                time.sleep(0.003)
                binary.write_bytes(b"new binary")
                image.write_bytes(b"new image")
                self.assertEqual(contract.main(["finish", "--receipt", str(receipt), "--binary", str(binary)]), 0)
                self.assertEqual(contract.main(["verify", "--receipt", str(receipt)]), 0)
                image.write_bytes(b"changed image")
                self.assertNotEqual(contract.main(["verify", "--receipt", str(receipt)]), 0)

    def test_binary_glob_rejects_old_and_records_all_new_executables(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source, image, receipt = root / "source", root / "image", root / "receipt.json"
            old = root / "target" / "old-test"
            old.parent.mkdir()
            source.write_bytes(b"source")
            image.write_bytes(b"image")
            old.write_bytes(b"old")
            old.chmod(0o755)
            with patch.object(contract, "production_source_set", return_value=[source]), patch.object(
                contract, "production_artifact_set", return_value=[image]
            ):
                self.assertEqual(contract.main(["begin", "--receipt", str(receipt), "--binary-glob", str(root / "target" / "*-test")]), 0)
                with self.assertRaises(ValueError):
                    contract.resolve_binary_globs([str(root / "target" / "*-test")], json.loads(receipt.read_text())["provenance"]["begin_ns"])
                time.sleep(0.003)
                new_a, new_b = root / "target" / "a-test", root / "target" / "b-test"
                for path in (new_a, new_b):
                    path.write_bytes(b"new")
                    path.chmod(0o755)
                image.write_bytes(b"new image")
                self.assertEqual(contract.main(["finish", "--receipt", str(receipt)]), 0)
                self.assertEqual(contract.main(["verify", "--receipt", str(receipt)]), 0)
                new_a.write_bytes(b"changed")
                self.assertNotEqual(contract.main(["verify", "--receipt", str(receipt)]), 0)

    def test_fixture_receipt_detects_artifact_set_and_hash_change(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "source"
            artifact = root / "artifact"
            source.write_bytes(b"source")
            artifact.write_bytes(b"artifact")
            receipt = {"contract_schema_version": 1, "state": "finished", "artifact_paths": [str(artifact)],
                       "provenance": {"schema_version": 1, "state": "finished", "begin_ns": 1, "finished_ns": 2,
                                      "sources": [contract.PROVENANCE.stat_file(source)],
                                      "binary": [contract.PROVENANCE.stat_file(artifact)], "images": []}}
            self.assertEqual(contract.paths_from_records(receipt["provenance"]["sources"], "source"), {str(source.resolve())})
            artifact.write_bytes(b"changed")
            with self.assertRaises(ValueError):
                contract.PROVENANCE.verify(type("Args", (), {"receipt": root / "missing"})())

    def test_broken_contract_json_is_rejected_without_traceback(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            receipt = Path(directory) / "receipt.json"
            receipt.write_text("[]", encoding="utf-8")
            self.assertNotEqual(contract.main(["verify", "--receipt", str(receipt)]), 0)
            receipt.write_text(json.dumps({"contract_schema_version": 1, "state": "finished", "source_paths": [1], "binary_paths": []}), encoding="utf-8")
            self.assertNotEqual(contract.main(["verify", "--receipt", str(receipt)]), 0)


if __name__ == "__main__":
    unittest.main()
