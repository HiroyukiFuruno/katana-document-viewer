"""Release が受入証跡を削除前に保持することを検証する。"""

from pathlib import Path
import re
import unittest

from dod_artifact_manifest import required_acceptance_file_paths


ROOT = Path(__file__).resolve().parents[2]


def evidence_upload_errors(workflow: str) -> list[str]:
    steps = re.split(r"(?m)^      - name: ", workflow)[1:]
    names = [step.splitlines()[0].strip() for step in steps]
    name = "Upload Storybook acceptance evidence"
    errors = []
    if names.count(name) != 1:
        return ["acceptance evidence upload must exist exactly once"]
    index = names.index(name)
    verify_name = "Verify Storybook acceptance evidence before upload"
    if names.count(verify_name) != 1:
        return ["acceptance evidence must be verified exactly once before upload"]
    verify_index = names.index(verify_name)
    before_cleanup = names.index("Free release verification build outputs")
    if not names.index("Release verify") < verify_index < index < before_cleanup:
        errors.append("acceptance evidence must be uploaded after verification and before cleanup")
    if verify_index + 1 != index:
        errors.append("acceptance evidence verification must immediately precede upload")
    if re.search(r"(?m)^        if:\s*(?!success\(\))", steps[verify_index]):
        errors.append("acceptance evidence verification must run on success")
    verify_command = (
        "acceptance_provenance_contract.py verify --receipt "
        "target/acceptance/source-provenance.json"
    )
    if verify_command not in steps[verify_index]:
        errors.append("acceptance provenance must be verified immediately before upload")
    step = steps[index]
    if re.search(r"(?m)^        if:\s*(?!success\(\))", step):
        errors.append("acceptance evidence upload must run on success")
    for required in (
        "uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9",
        "target/acceptance/",
        "target/kdv-storybook-*.png",
        "if-no-files-found: error",
    ):
        if required not in step:
            errors.append(f"missing acceptance evidence upload setting: {required}")
    return errors


class ReleaseAcceptanceEvidenceTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.workflow = (ROOT / ".github/workflows/release.yml").read_text(encoding="utf-8")

    def test_release_uploads_complete_evidence_before_cleanup(self):
        self.assertEqual([], evidence_upload_errors(self.workflow))
        acceptance = ROOT / "target/acceptance"
        for path in required_acceptance_file_paths():
            self.assertTrue(
                path.is_relative_to(acceptance)
                or (path.parent == ROOT / "target" and path.match("kdv-storybook-*.png")),
                f"required acceptance artifact is outside the upload: {path}",
            )

    def test_missing_evidence_or_failure_only_upload_is_rejected(self):
        without_acceptance = self.workflow.replace(
            "target/acceptance/\n            target/kdv-storybook-*.png",
            "target/kdv-storybook-*.png",
        )
        failure_only = self.workflow.replace(
            "- name: Upload Storybook acceptance evidence\n",
            "- name: Upload Storybook acceptance evidence\n        if: failure()\n",
        )
        self.assertTrue(evidence_upload_errors(without_acceptance))
        self.assertTrue(evidence_upload_errors(failure_only))
        without_verify = self.workflow.replace(
            "Verify Storybook acceptance evidence before upload", "Unverified acceptance evidence"
        )
        self.assertTrue(evidence_upload_errors(without_verify))
        failure_only_verify = self.workflow.replace(
            "- name: Verify Storybook acceptance evidence before upload\n",
            "- name: Verify Storybook acceptance evidence before upload\n        if: failure()\n",
        )
        self.assertTrue(evidence_upload_errors(failure_only_verify))

    def test_release_workflows_preserve_footnote_failure_trace(self):
        for name in ("release.yml", "release-preflight.yml"):
            with self.subTest(workflow=name):
                workflow = (ROOT / ".github/workflows" / name).read_text(encoding="utf-8")
                self.assertIn('KDV_FOOTNOTE_FILE_TRACE="$RUNNER_TEMP/storybook-footnote-files.trace"', workflow)
                self.assertIn("${{ runner.temp }}/storybook-footnote-files.trace", workflow)
                self.assertIn("sudo apt-get install -y strace", workflow)


if __name__ == "__main__":
    unittest.main()
