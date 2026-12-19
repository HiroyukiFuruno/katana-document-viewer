import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


SCRIPT = Path(__file__).with_name("generate-storybook-live-acceptance-artifact.sh")


class StorybookLiveBinaryPathTest(unittest.TestCase):
    @staticmethod
    def stub(root: Path) -> tuple[Path, Path]:
        binary = root / "stub binary"
        args = root / "stub args"
        binary.write_text(
            "#!/bin/sh\n"
            "printf '%s\\n' \"$@\" > \"$STUB_ARGS\"\n"
            "exit 17\n",
            encoding="utf-8",
        )
        binary.chmod(0o755)
        return binary, args

    def run_script(self, script: Path, *, args: Path, output: Path, cargo_target: Path | None) -> None:
        environment = os.environ.copy()
        environment.update(
            STUB_ARGS=str(args),
            STORYBOOK_LIVE_ACCEPTANCE_DIR=str(output),
        )
        for name in (
            "STORYBOOK_LIVE_ACCEPTANCE_OUT",
            "STORYBOOK_LIVE_ACCEPTANCE_LIGHT_OUT",
            "STORYBOOK_LIVE_ACCEPTANCE_MANIFEST_OUT",
            "STORYBOOK_LIVE_ACCEPTANCE_LOG",
        ):
            environment.pop(name, None)
        if cargo_target is None:
            environment.pop("CARGO_TARGET_DIR", None)
        else:
            environment["CARGO_TARGET_DIR"] = str(cargo_target)
        result = subprocess.run(["bash", str(script)], env=environment, capture_output=True, text=True)
        self.assertEqual(result.returncode, 17, result.stderr)
        self.assertEqual(args.read_text(encoding="utf-8").splitlines()[0], "--live-acceptance-artifact")

    def test_explicit_target_with_spaces_executes_that_binary(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            args = root / "stub args"
            binary = root / "cargo target with spaces" / "release" / "kdv-storybook"
            binary.parent.mkdir(parents=True)
            stub, _ = self.stub(root)
            shutil.copy2(stub, binary)
            binary.chmod(0o755)
            self.run_script(
                SCRIPT,
                args=args,
                output=root / "acceptance output",
                cargo_target=binary.parents[1],
            )

    def test_default_target_is_relative_to_script_workspace_copy(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            copied = root / "workspace" / "scripts" / "release" / SCRIPT.name
            copied.parent.mkdir(parents=True)
            shutil.copy2(SCRIPT, copied)
            stub, args = self.stub(root / "workspace")
            default_binary = root / "workspace" / "target" / "release" / "kdv-storybook"
            default_binary.parent.mkdir(parents=True)
            shutil.copy2(stub, default_binary)
            default_binary.chmod(0o755)
            self.run_script(
                copied,
                args=args,
                output=root / "workspace" / "target" / "acceptance",
                cargo_target=None,
            )


if __name__ == "__main__":
    unittest.main()
