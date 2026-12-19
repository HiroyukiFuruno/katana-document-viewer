from __future__ import annotations

import hashlib
import importlib.util
import tempfile
import unittest
from pathlib import Path


MODULE_PATH = Path(__file__).with_name("verify_katana_reference_inputs.py")
SPEC = importlib.util.spec_from_file_location("verify_katana_reference_inputs", MODULE_PATH)
assert SPEC and SPEC.loader
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class VerifyKatanAReferenceInputsTests(unittest.TestCase):
    def setUp(self) -> None:
        self.tempdir = tempfile.TemporaryDirectory()
        self.root = Path(self.tempdir.name)
        (self.root / "scripts/screenshot").mkdir(parents=True)
        (self.root / "assets/fixtures").mkdir(parents=True)
        self.fixture = b"# sample\n"
        (self.root / "assets/fixtures/sample.md").write_bytes(self.fixture)
        lock = '''version = 4

[[package]]
name = "katana-render-runtime"
version = "0.4.26"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "abc"
'''
        for relative in MODULE.LOCKFILES:
            (self.root / relative).write_text(lock, encoding="utf-8")

    def tearDown(self) -> None:
        self.tempdir.cleanup()

    def sha(self) -> str:
        return hashlib.sha256(self.fixture).hexdigest()

    def test_registry_version_and_fixture_pass(self) -> None:
        MODULE.verify(self.root, "0.4.26", self.sha())

    def test_wrong_version_rejected(self) -> None:
        path = self.root / "Cargo.lock"
        path.write_text(path.read_text().replace('0.4.26', '0.4.25'), encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "expected"):
            MODULE.verify(self.root, "0.4.26", self.sha())

    def test_path_source_rejected(self) -> None:
        path = self.root / "Cargo.lock"
        path.write_text(path.read_text().replace(
            'source = "registry+https://github.com/rust-lang/crates.io-index"',
            'source = "path+file:///tmp/katana-render-runtime"'), encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "registry"):
            MODULE.verify(self.root, "0.4.26", self.sha())

    def test_git_source_rejected(self) -> None:
        path = self.root / "scripts/screenshot/Cargo.lock"
        path.write_text(path.read_text().replace(
            'source = "registry+https://github.com/rust-lang/crates.io-index"',
            'source = "git+https://github.com/example/krr#abc"'), encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "registry"):
            MODULE.verify(self.root, "0.4.26", self.sha())

    def test_other_registry_rejected(self) -> None:
        path = self.root / "Cargo.lock"
        path.write_text(path.read_text().replace(
            'source = "registry+https://github.com/rust-lang/crates.io-index"',
            'source = "registry+https://example.invalid/index"'), encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "crates.io"):
            MODULE.verify(self.root, "0.4.26", self.sha())

    def test_duplicate_package_rejected(self) -> None:
        path = self.root / "Cargo.lock"
        lock = path.read_text()
        duplicate = lock[lock.index("[[package]]"):]
        path.write_text(lock + "\n" + duplicate, encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "exactly one"):
            MODULE.verify(self.root, "0.4.26", self.sha())

    def test_fixture_mismatch_rejected(self) -> None:
        with self.assertRaisesRegex(ValueError, "fixture SHA256 mismatch"):
            MODULE.verify(self.root, "0.4.26", "0" * 64)


if __name__ == "__main__":
    unittest.main()
