from __future__ import annotations

import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import scripts.release.acceptance_provenance_contract as contract
import scripts.release.stage_acceptance_binaries as stage


class StageAcceptanceBinariesCleanupMixin:
    @unittest.skipUnless(shutil.which("cargo"), "Cargo is required")
    def test_cargo_profile_clean_preserves_acceptance_staging(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "Cargo.toml").write_text(
                '[package]\nname="stage-fixture"\nversion="0.1.0"\nedition="2021"\n',
                encoding="utf-8",
            )
            (root / "src").mkdir()
            (root / "src" / "lib.rs").write_text("pub fn fixture() {}\n", encoding="utf-8")
            acceptance = root / "target" / "acceptance"
            acceptance.mkdir(parents=True)
            marker = acceptance / "staged-binary"
            marker.write_bytes(b"proof")
            target_png = root / "target" / "screenshot.png"
            target_png.write_bytes(b"screenshot")
            metadata = subprocess.run(
                ["cargo", "metadata", "--no-deps", "--format-version", "1"],
                cwd=root,
                capture_output=True,
                text=True,
            )
            self.assertEqual(metadata.returncode, 0, metadata.stderr)
            for profile, directory_name in (("dev", "debug"), ("release", "release")):
                path = root / "target" / directory_name / "fixture"
                path.parent.mkdir(parents=True)
                path.write_bytes(b"generated")
                subprocess.run(
                    ["cargo", "clean", "--profile", profile],
                    cwd=root,
                    check=True,
                    capture_output=True,
                    text=True,
                )
                self.assertTrue(marker.is_file())
                self.assertTrue(target_png.is_file())
                self.assertFalse(path.exists())

    @unittest.skipUnless(shutil.which("cargo"), "Cargo is required")
    def test_receipt_remains_verifiable_after_profile_cleanup(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "src").mkdir()
            (root / "src/lib.rs").write_text("pub fn f() {}\n", encoding="utf-8")
            (root / "Cargo.toml").write_text(
                '[package]\nname="receipt-fixture"\nversion="0.1.0"\nedition="2021"\n',
                encoding="utf-8",
            )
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
                self.assertEqual(
                    contract.main(
                        [
                            "begin",
                            "--receipt",
                            str(receipt),
                            "--binary",
                            str(staged_binary),
                            "--binary-glob",
                            str(staged / "test-*"),
                        ]
                    ),
                    0,
                )
                for path in (binary, test_binary, image):
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_bytes(path.name.encode())
                binary.chmod(0o755)
                test_binary.chmod(0o755)
                stage.stage(receipt, [str(binary)], [str(test_binary)], staged)
                self.assertEqual(
                    contract.main(["finish", "--receipt", str(receipt), "--binary", str(staged_binary)]),
                    0,
                )
                for profile in ("dev", "release"):
                    subprocess.run(
                        ["cargo", "clean", "--profile", profile],
                        cwd=root,
                        check=True,
                        capture_output=True,
                    )
                self.assertEqual(contract.main(["verify", "--receipt", str(receipt)]), 0)
