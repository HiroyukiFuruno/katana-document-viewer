"""実際の just と Cargo を使い、検証単位の所有者と出力を照合する。"""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[3]
TARGETS = ("CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "CARGO_BUILD_BUILD_DIR")
BOUNDARY = (*TARGETS, "CI", "KDV_RELEASE_VERIFICATION", "RUST_VERIFY_SCRATCH_DIR", "KDV_RUST_VERIFY_OWNER",
            "KDV_RUST_VERIFY_TRACE", "KDV_RUST_VERIFY_STAGE", "CARGO", "RUSTC_WRAPPER",
            "RUSTC_WORKSPACE_WRAPPER", "CARGO_BUILD_RUSTC_WRAPPER", "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER")


@unittest.skipUnless(os.name == "posix" and shutil.which("lsof"), "POSIX local output owner")
class VerificationRecipes(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name).resolve()
        self.env = {k: v for k, v in os.environ.items() if k not in BOUNDARY}
        self.env.update(CARGO_HOME=str(self.root / "cargo-home"), CARGO_NET_OFFLINE="true",
                        WORKSPACE_RUST_CACHE="0", PYTHONDONTWRITEBYTECODE="1")
        (self.root / "scripts").symlink_to(ROOT / "scripts", target_is_directory=True)
        shutil.copytree(ROOT / "just", self.root / "just")
        shutil.copyfile(ROOT / "Justfile", self.root / "Justfile")
        (self.root / "Cargo.toml").write_text(
            '[workspace]' + '\nmembers=["viewer","story"]\nresolver="2"\n'
            '[workspace.package]\nversion = "0.0.1"\n'
        )
        for folder, package in (("viewer", "katana-document-viewer"), ("story", "kdv-storybook")):
            path = self.root / folder
            (path / "src").mkdir(parents=True)
            (path / "Cargo.toml").write_text(
                f'[package]\nname="{package}"\nversion.workspace=true\nedition="2021"\n'
            )
            (path / "src/lib.rs").write_text(
                '#[test] fn renders() {}\n'
                '#[test] fn mouse_click_uses_external_scroll_for_scroll_independent_scene() {}\n'
            )
        self.invoke("cargo", "generate-lockfile", "--offline")

    def invoke(self, *args, failure=False):
        proc = subprocess.run(args, cwd=self.root, env=self.env, text=True, capture_output=True)
        self.assertEqual(proc.returncode != 0, failure, proc.stdout + proc.stderr)
        return proc

    def receipts(self):
        return list((self.root / "tmp/verification").glob("outputs-*.json"))

    def test_sequence_owns_one_output_until_storybook_finishes(self):
        result = self.invoke("just", "verify-local", "workspace-test test")
        self.assertIn("1 passed; 0 failed", result.stdout)
        receipts = self.receipts()
        self.assertEqual(len(receipts), 1)
        receipt = json.loads(receipts[0].read_text())
        events = receipt["invocations"]
        self.assertEqual([item["stage"] for item in events], ["workspace-test", "test", "test", "test"])
        self.assertEqual([item["package"] for item in events], [None, None, "kdv-storybook", "kdv-storybook"])
        for event in events:
            self.assertEqual(event["target"], receipt["target"])
            self.assertEqual(event["build_dir"], receipt["target"])
            self.assertEqual(event["owner_pid"], receipt["owner_pid"])
        self.assertTrue(receipt["reclaimed"])
        self.assertGreater(receipt["before_cleanup_bytes"], 0)
        self.assertFalse(Path(receipt["target"]).parent.exists())
        self.assertFalse((self.root / "target/debug").exists())

    def test_explicit_outer_output_is_reused_and_retained(self):
        target = self.root / "outer"
        target.mkdir()
        (target / "keep").write_text("external")
        trace = self.root / "external.jsonl"
        self.env.update({key: str(target) for key in TARGETS})
        self.env["RUST_VERIFY_SCRATCH_DIR"] = str(self.root)
        self.env["KDV_RUST_VERIFY_TRACE"] = str(trace)
        self.invoke("just", "verify-local", "workspace-test test")
        events = [json.loads(line) for line in trace.read_text().splitlines()]
        self.assertEqual(len(events), 4)
        self.assertEqual({event["target"] for event in events}, {str(target)})
        self.assertEqual({event["external_root"] for event in events}, {str(self.root)})
        self.assertEqual({event["owner_pid"] for event in events}, {None})
        self.assertEqual({event["build_dir"] for event in events}, {str(target)})
        self.assertTrue((target / "debug").is_dir())
        self.assertEqual((target / "keep").read_text(), "external")
        self.assertEqual(self.receipts(), [])

    def test_cargo_config_and_measurements_stay_outside_local_ownership(self):
        config = self.root / ".cargo"
        config.mkdir()
        (config / "config.toml").write_text('[build]\ntarget-dir="configured"\n')
        self.invoke("just", "verify-local", "workspace-test")
        self.assertTrue((self.root / "configured/debug").is_dir())
        for stage in ("coverage", "release-check", "publish", "--justfile"):
            self.invoke("just", "verify-local", stage, failure=True)
        self.assertEqual(self.receipts(), [])

    def test_release_sequence_preserves_the_previous_contract_build(self):
        self.env["KDV_RELEASE_VERIFICATION"] = "1"
        self.invoke("just", "workspace-test")
        self.assertTrue((self.root / "target/debug").is_dir())
        self.assertEqual(self.receipts(), [])
