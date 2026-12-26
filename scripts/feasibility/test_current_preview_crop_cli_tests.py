import json
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory
from test_current_preview_crop_support import VERIFIER_PATH, geometry_document, manifest_document, CurrentPreviewCropTestsBase


class CurrentPreviewCropCliTests(CurrentPreviewCropTestsBase):
    def test_storybook_can_create_native_fixture_via_public_entrypoint(self) -> None:
        with TemporaryDirectory() as directory:
            subprocess.run(
                [sys.executable, "-B", "-c",
                 "import sys; from pathlib import Path; "
                 "from test_current_preview_crop import write_native_fixture; "
                 "write_native_fixture(Path(sys.argv[1]), 'full', 'none')", directory],
                cwd=VERIFIER_PATH.parent,
                check=True,
            )
            self.assertEqual(
                {path.name for path in Path(directory).iterdir()},
                {"manifest.json", "crop.png", "full.png", "geometry.json"},
            )

    def test_manifest_accepts_finite_float_geometry(self) -> None:
        contract = self.declaration["geometry_contract"]
        for key in ("config", "font_scale", "scroll_y", "content_top_y"):
            contract[key] = float(contract[key])
        contract["viewport"] = {key: float(value) for key, value in contract["viewport"].items()}
        self.write_manifest()
        self.assertTrue(self.verify_preserving_inputs()["provenance_verified"])

    def test_json_duplicate_keys_are_rejected(self) -> None:
        for target, field in ((self.manifest, "expected_ui_frame_nr"), (self.geometry, "ui_pass_frame_nr")):
            with self.subTest(target=target.name):
                self.write_manifest()
                self.write_geometry(geometry_document())
                raw = target.read_text(encoding="utf-8")
                target.write_text(raw.replace(f'"{field}": 1223', f'"{field}": 0, "{field}": 1223'), encoding="utf-8")
                if target == self.geometry:
                    self.refresh_hashes()
                    self.write_manifest()
                self.reject("duplicate JSON key")

    def test_json_nonfinite_numbers_are_rejected(self) -> None:
        for target in (self.manifest, self.geometry):
            for token in ("NaN", "Infinity", "-Infinity", "1e999"):
                with self.subTest(target=target.name, token=token):
                    self.write_geometry(geometry_document())
                    self.refresh_hashes()
                    self.write_manifest()
                    raw = target.read_text(encoding="utf-8")
                    target.write_text(raw[:-1] + f', "hostile_numeric_declaration": {token}' + "}", encoding="utf-8")
                    if target == self.geometry:
                        self.refresh_hashes()
                        self.write_manifest()
                    self.reject("numeric constant|non-finite")

    def test_dependency_versions_require_valid_semver(self) -> None:
        for key in ("KDV", "KUC", "KRR"):
            for value in ("", " ", "v1.2.3", "1.2", "01.2.3", "1.2.3-01", "1.2.3+", 123):
                with self.subTest(key=key, value=value):
                    self.declaration = manifest_document()
                    self.declaration["dependency_versions"][key] = value
                    self.refresh_hashes()
                    self.write_manifest()
                    self.reject(f"dependency_versions.{key}")

    def test_dependency_versions_accept_prerelease_and_build(self) -> None:
        self.declaration["dependency_versions"] = {"KDV": "1.2.3-rc.1+build.001", "KUC": "0.0.0", "KRR": "1.2.3-alpha-beta"}
        self.write_manifest()
        self.assertTrue(self.verify_preserving_inputs()["provenance_verified"])

    def test_bad_ihdr_crc_is_rejected(self) -> None:
        png = bytearray(self.crop.read_bytes())
        png[29] ^= 1
        self.crop.write_bytes(png)
        self.refresh_hashes()
        self.write_manifest()
        self.reject("IHDR CRC")

    def test_cli_success_and_failure_preserve_inputs(self) -> None:
        args = [sys.executable, "-B", str(VERIFIER_PATH), "--manifest", str(self.manifest), "--crop", str(self.crop), "--full", str(self.full), "--geometry", str(self.geometry)]
        before = {path: path.read_bytes() for path in (self.manifest, self.crop, self.full, self.geometry)}
        result = subprocess.run(args, capture_output=True, text=True, check=False)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue(json.loads(result.stdout)["provenance_verified"])
        self.assertEqual({path: path.read_bytes() for path in before}, before)
        doc = geometry_document()
        del doc["interaction_state"]["active_editor_line"]
        self.set_geometry(doc)
        before = {path: path.read_bytes() for path in before}
        result = subprocess.run(args, capture_output=True, text=True, check=False)
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(result.stdout, "")
        self.assertIn("active_editor_line must exist", result.stderr)
        self.assertNotIn("Traceback", result.stderr)
        self.assertEqual({path: path.read_bytes() for path in before}, before)

    def test_cli_pins_the_scorer_fixture(self) -> None:
        args = [sys.executable, "-B", str(VERIFIER_PATH), "--manifest", str(self.manifest), "--crop", str(self.crop), "--full", str(self.full), "--geometry", str(self.geometry), "--expected-fixture"]
        before = {path: path.read_bytes() for path in (self.manifest, self.crop, self.full, self.geometry)}
        matching = subprocess.run([*args, "katana/sample_diagrams.md"], capture_output=True, text=True, check=False)
        self.assertEqual(matching.returncode, 0, matching.stderr)
        mismatching = subprocess.run([*args, "katana/sample.md"], capture_output=True, text=True, check=False)
        self.assertNotEqual(mismatching.returncode, 0)
        self.assertIn("does not match the scorer fixture", mismatching.stderr)
        self.assertEqual(mismatching.stdout, "")
        self.assertEqual({path: path.read_bytes() for path in before}, before)

    def test_cli_pins_the_typography_scorer_fixture(self) -> None:
        self.declaration["fixture"] = "katana/sample.md"
        self.write_manifest()
        args = [sys.executable, "-B", str(VERIFIER_PATH), "--manifest", str(self.manifest), "--crop", str(self.crop), "--full", str(self.full), "--geometry", str(self.geometry), "--expected-fixture"]
        before = {path: path.read_bytes() for path in (self.manifest, self.crop, self.full, self.geometry)}
        matching = subprocess.run([*args, "katana/sample.md"], capture_output=True, text=True, check=False)
        self.assertEqual(matching.returncode, 0, matching.stderr)
        mismatching = subprocess.run([*args, "katana/sample_diagrams.md"], capture_output=True, text=True, check=False)
        self.assertNotEqual(mismatching.returncode, 0)
        self.assertIn("does not match the scorer fixture", mismatching.stderr)
        self.assertEqual(mismatching.stdout, "")
        self.assertEqual({path: path.read_bytes() for path in before}, before)
