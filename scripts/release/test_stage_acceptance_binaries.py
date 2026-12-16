from __future__ import annotations

import json
import os
import shutil
import subprocess
import tempfile
import time
import unittest
from pathlib import Path
from unittest.mock import patch

import scripts.release.acceptance_provenance_contract as contract
import scripts.release.stage_acceptance_binaries as stage


class StageAcceptanceBinariesTests(unittest.TestCase):
    def test_accepts_old_or_current_cargo_test_binary_layout(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            receipt = root / "receipt.json"
            output = root / "target" / "acceptance"
            receipt.write_text(json.dumps({"state": "begun", "provenance": {"begin_ns": 1}}), encoding="utf-8")
            old = root / "target" / "debug" / "deps" / "kdv_storybook-old"
            current = root / "target" / "debug" / "build" / "kdv-storybook" / "hash" / "out" / "kdv_storybook-current"
            old.parent.mkdir(parents=True)
            current.parent.mkdir(parents=True)
            release = root / "target" / "release" / "kdv-storybook"
            release.parent.mkdir(parents=True)
            release.write_bytes(b"release")
            release.chmod(0o755)
            for path in (old, current):
                path.write_bytes(path.name.encode())
                path.chmod(0o755)

            current.unlink()
            old_only = stage.stage(
                receipt,
                [str(release)],
                [],
                output / "old-only",
                [
                    str(root / "target" / "debug" / "deps" / "kdv_storybook-*"),
                    str(root / "target" / "debug" / "build" / "kdv-storybook" / "*" / "out" / "kdv_storybook-*")
                ],
            )
            old.unlink()
            current.write_bytes(current.name.encode())
            current.chmod(0o755)
            current_only = stage.stage(
                receipt,
                [str(release)],
                [],
                output / "current-only",
                [
                    str(root / "target" / "debug" / "deps" / "kdv_storybook-missing-*"),
                    str(root / "target" / "debug" / "build" / "kdv-storybook" / "*" / "out" / "kdv_storybook-*")
                ],
            )
            current.write_bytes(current.name.encode())
            current.chmod(0o755)
            old.write_bytes(old.name.encode())
            old.chmod(0o755)
            both = stage.stage(
                receipt,
                [str(release)],
                [],
                output / "both",
                [
                    str(root / "target" / "debug" / "deps" / "kdv_storybook-*"),
                    str(root / "target" / "debug" / "build" / "kdv-storybook" / "*" / "out" / "kdv_storybook-*"),
                ],
            )
            self.assertEqual({path.name for path in old_only}, {release.name, old.name})
            self.assertEqual({path.name for path in current_only}, {release.name, current.name})
            self.assertEqual({path.name for path in both}, {release.name, old.name, current.name})

    def test_rejects_old_candidates_only_when_they_are_stale(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            receipt = root / "receipt.json"
            old = root / "target" / "debug" / "deps" / "kdv_storybook-old"
            old.parent.mkdir(parents=True)
            old.write_bytes(b"old")
            old.chmod(0o755)
            receipt.write_text(json.dumps({"state": "begun", "provenance": {"begin_ns": time.time_ns()}}), encoding="utf-8")
            release = root / "target" / "release" / "kdv-storybook"
            release.parent.mkdir(parents=True)
            release.write_bytes(b"release")
            release.chmod(0o755)
            with self.assertRaisesRegex(ValueError, "no new executable candidates"):
                stage.stage(
                    receipt,
                    [str(release)],
                    [],
                    root / "target" / "acceptance",
                    [str(root / "target" / "debug" / "deps" / "kdv_storybook-*"), str(root / "target" / "debug" / "build" / "kdv-storybook" / "*" / "out" / "kdv_storybook-*")],
                )

    def test_disambiguates_same_name_from_both_cargo_layouts(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            receipt = root / "receipt.json"
            receipt.write_text(json.dumps({"state": "begun", "provenance": {"begin_ns": 1}}), encoding="utf-8")
            release = root / "target" / "release" / "kdv-storybook"
            old = root / "target" / "debug" / "deps" / "kdv_storybook-same"
            current = root / "target" / "debug" / "build" / "kdv-storybook" / "hash" / "out" / "kdv_storybook-same"
            for path, data in ((release, b"release"), (old, b"old"), (current, b"current")):
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(data)
                path.chmod(0o755)
            staged = stage.stage(
                receipt,
                [str(release)],
                [],
                root / "target" / "acceptance",
                [
                    str(root / "target" / "debug" / "deps" / "kdv_storybook-*"),
                    str(root / "target" / "debug" / "build" / "kdv-storybook" / "*" / "out" / "kdv_storybook-*"),
                ],
            )
            names = {path.name for path in staged}
            self.assertIn(release.name, names)
            self.assertIn(old.name, names)
            self.assertEqual(len([name for name in names if name.startswith("kdv_storybook-same-")]), 1)

    def test_cli_accepts_an_alternative_layout(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            receipt = root / "receipt.json"
            receipt.write_text(json.dumps({"state": "begun", "provenance": {"begin_ns": 1}}), encoding="utf-8")
            release = root / "target" / "release" / "kdv-storybook"
            old = root / "target" / "debug" / "deps" / "kdv_storybook-old"
            for path, data in ((release, b"release"), (old, b"old")):
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(data)
                path.chmod(0o755)
            self.assertEqual(
                stage.main([
                    "--receipt", str(receipt),
                    "--binary", str(release),
                    "--binary-glob-alternative", str(root / "target" / "debug" / "deps" / "kdv_storybook-*"),
                    "--binary-glob-alternative", str(root / "target" / "debug" / "build" / "kdv-storybook" / "*" / "out" / "kdv_storybook-*"),
                    "--output-dir", str(root / "target" / "acceptance"),
                ]),
                0,
            )

    def test_stages_multiple_binaries_preserving_time_and_bytes(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "release-viewer"
            test_a, test_b = root / "a-test", root / "b-test"
            receipt = root / "receipt.json"
            output = root / "target" / "acceptance"
            (root / "ignored-test.d").write_text("dependency\n", encoding="utf-8")
            receipt.write_text(json.dumps({"state": "begun", "provenance": {"begin_ns": time.time_ns() - 1_000_000}}), encoding="utf-8")
            for path, data in ((source, b"release"), (test_a, b"a"), (test_b, b"b")):
                path.write_bytes(data)
                path.chmod(0o755)
            result = stage.stage(receipt, [str(source)], [str(root / "*-test")], output)
            self.assertEqual(len(result), 3)
            for path in result:
                self.assertEqual(path.read_bytes(), (source if path.name == source.name else root / path.name).read_bytes())
                self.assertEqual(path.stat().st_mtime_ns, (source if path.name == source.name else root / path.name).stat().st_mtime_ns)

    def test_rejects_old_missing_and_duplicate_binary(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            receipt = root / "receipt.json"
            binary = root / "viewer"
            binary.write_bytes(b"x")
            binary.chmod(0o755)
            receipt.write_text(json.dumps({"state": "begun", "provenance": {"begin_ns": time.time_ns()}}), encoding="utf-8")
            with self.assertRaises(ValueError):
                stage.stage(receipt, [str(binary)], [], root / "target" / "acceptance")
            receipt.write_text(json.dumps({"state": "begun", "provenance": {"begin_ns": 1}}), encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "binary glob has no new executable candidates"):
                stage.stage(receipt, [str(binary)], [str(root / "missing-*")], root / "target" / "acceptance")
            with self.assertRaises(ValueError):
                stage.stage(receipt, [str(binary), str(binary)], [], root / "target" / "acceptance")
            receipt.write_text(json.dumps({"state": "finished", "provenance": {"begin_ns": 1}}), encoding="utf-8")
            with self.assertRaises(ValueError):
                stage.stage(receipt, [str(binary)], [], root / "target" / "acceptance")

    @unittest.skipUnless(shutil.which("cargo"), "Cargo is required")
    def test_cargo_profile_clean_preserves_acceptance_staging(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "Cargo.toml").write_text('[package]\nname="stage-fixture"\nversion="0.1.0"\nedition="2021"\n', encoding="utf-8")
            (root / "src").mkdir()
            (root / "src" / "lib.rs").write_text("pub fn fixture() {}\n", encoding="utf-8")
            acceptance = root / "target" / "acceptance"
            acceptance.mkdir(parents=True)
            marker = acceptance / "staged-binary"
            marker.write_bytes(b"proof")
            target_png = root / "target" / "screenshot.png"
            target_png.write_bytes(b"screenshot")
            metadata = subprocess.run(["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=root, capture_output=True, text=True)
            self.assertEqual(metadata.returncode, 0, metadata.stderr)
            for profile, directory_name in (("dev", "debug"), ("release", "release")):
                path = root / "target" / directory_name / "fixture"
                path.parent.mkdir(parents=True)
                path.write_bytes(b"generated")
                subprocess.run(["cargo", "clean", "--profile", profile], cwd=root, check=True, capture_output=True, text=True)
                self.assertTrue(marker.is_file())
                self.assertTrue(target_png.is_file())
                self.assertFalse(path.exists())

    @unittest.skipUnless(shutil.which("cargo"), "Cargo is required")
    def test_receipt_remains_verifiable_after_profile_cleanup(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "src").mkdir()
            (root / "src/lib.rs").write_text("pub fn f() {}\n", encoding="utf-8")
            (root / "Cargo.toml").write_text('[package]\nname="receipt-fixture"\nversion="0.1.0"\nedition="2021"\n', encoding="utf-8")
            source = root / "src/lib.rs"
            receipt = root / "target/acceptance/receipt.json"
            receipt.parent.mkdir(parents=True)
            binary = root / "target/release/viewer"
            test_binary = root / "target/debug/build/story/test-binary"
            image = root / "target/screenshot.png"
            staged = root / "target/acceptance/binaries"
            staged_binary = staged / binary.name
            with patch.object(contract, "production_source_set", return_value=[source]), patch.object(
                contract, "production_artifact_set", return_value=[image]
            ):
                self.assertEqual(contract.main(["begin", "--receipt", str(receipt), "--binary", str(staged_binary),
                                                "--binary-glob", str(staged / "test-*")]), 0)
                for path in (binary, test_binary, image):
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_bytes(path.name.encode())
                binary.chmod(0o755)
                test_binary.chmod(0o755)
                stage.stage(receipt, [str(binary)], [str(test_binary)], staged)
                self.assertEqual(contract.main(["finish", "--receipt", str(receipt), "--binary", str(staged_binary)]), 0)
                for profile in ("dev", "release"):
                    subprocess.run(["cargo", "clean", "--profile", profile], cwd=root, check=True, capture_output=True)
                self.assertEqual(contract.main(["verify", "--receipt", str(receipt)]), 0)


if __name__ == "__main__":
    unittest.main()
