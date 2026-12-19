from __future__ import annotations

from collections import defaultdict
from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
import builtins
import dis
import inspect
from pathlib import Path
import runpy
import subprocess
import sys
from tempfile import TemporaryDirectory
from types import CodeType
import unittest
from unittest.mock import patch

from scripts.release.dod_artifact_freshness import (
    acceptance_source_path_requires_fresh_artifact, dirty_source_paths,
)
from scripts.release.dod_source_tracking import git_tracked_source_file_labels
from scripts.release.dod_cli_runner import interaction_router_source, run_cli
from scripts.release.dod_config_core import ROOT, REMAINING_PLAN
from scripts.release.dod_kuc_ledger import kuc_interaction_target_dependency_errors
from scripts.release.dod_runtime_contracts import release_test_entrypoint_isolation_errors
from scripts.release.git_fixture_environment import isolated_git_fixture
from scripts.release.justfile_source import effective_justfile_text


def _global_reads(code):
    for op in dis.get_instructions(code):
        if op.opname in {"LOAD_GLOBAL", "LOAD_FROM_DICT_OR_GLOBALS"}:
            yield op.argval
    for child in code.co_consts:
        if isinstance(child, CodeType):
            yield from _global_reads(child)


def _missing_names(namespace):
    for name, function in namespace.items():
        if not inspect.isfunction(function) or function.__globals__ is not namespace:
            continue
        missing = set(_global_reads(function.__code__)) - namespace.keys() - vars(builtins).keys()
        if missing:
            yield name, sorted(missing)


class ProductionInputTest(unittest.TestCase):
    def test_release_modules_resolve_helper_names(self):
        # 実際の画像が揃うまで呼ばれない分岐も、ビルド前に依存の欠落を調べる。
        directory = Path(__file__).resolve().parent
        entries = ("assert-viewer-recovery-dod.py", "verify-release-contract.py",
                   "verify-registry-consumer-link.py", "acceptance_provenance_contract.py")
        with patch.object(sys, "path", [str(directory), *sys.path]):
            for entry in entries:
                runpy.run_path(str(directory / entry))
        for key, module in list(sys.modules.items()):
            source = getattr(module, "__file__", None)
            if source and Path(source).parent == directory and not Path(source).name.startswith("test_"):
                with self.subTest(module=key):
                    self.assertEqual(list(_missing_names(vars(module))), [])

    def test_nested_missing_name_is_detected(self):
        code = compile("def check(): return [unbound(x) for x in range(1)]", "fixture", "exec")
        self.assertEqual(set(_global_reads(code)), {"unbound", "range"})

    def test_kuc_dependency_uses_the_connected_router(self):
        def errors(source):
            return kuc_interaction_target_dependency_errors(
                REMAINING_PLAN.read_text(encoding="utf-8"),
                (ROOT / "Cargo.toml").read_text(encoding="utf-8"),
                (ROOT / "Cargo.lock").read_text(encoding="utf-8"),
                source,
            )

        source = interaction_router_source(ROOT / "tools/kdv-storybook/src")
        self.assertEqual(errors(source), [])
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "mouse_host_action.rs").write_text("mod other;", encoding="utf-8")
            (root / "mouse_host_action_router.rs").write_text(source, encoding="utf-8")
            self.assertTrue(errors(interaction_router_source(root)))

    def test_real_test_recipe_is_isolated(self):
        just = effective_justfile_text(ROOT / "Justfile")
        self.assertEqual(release_test_entrypoint_isolation_errors(just), [])
        generic = "{{CARGO}} test -j {{JOBS}} --workspace --all-targets --all-features --locked"
        unsafe = just.replace("test:\n", f"test:\n    {generic}\n", 1)
        self.assertTrue(release_test_entrypoint_isolation_errors(unsafe))


class SourceInventoryTest(unittest.TestCase):
    def setUp(self):
        # pre-push が参照する実リポジトリに検証用の Git 操作を向けない。
        self.enterContext(isolated_git_fixture())

    def test_tracked_and_dirty_sources_with_long_input_and_renames(self):
        with TemporaryDirectory() as tmp:
            root = Path(tmp).resolve()

            def git(*args):
                subprocess.run(["git", *args], cwd=root, capture_output=True, check=True)

            git("init")
            git("config", "core.hooksPath", str(root / ".git/no-hooks"))
            original = root / "source file.rs"
            original.write_text("test", encoding="utf-8")
            git("add", ".")
            git("-c", "user.name=Test", "-c", "user.email=test@example.com",
                "-c", "commit.gpgSign=false", "commit", "-m", "fixture")
            self.assertEqual(dirty_source_paths(root), set())
            renamed = root / "変更後.rs"
            git("mv", original.name, renamed.name)
            extra = root / "new file.rs"
            extra.write_text("test", encoding="utf-8")
            self.assertEqual(dirty_source_paths(root), {original, renamed, extra})
            paths = tuple(root / f"source-{i:06d}.rs" for i in range(3000))
            labels = git_tracked_source_file_labels(root, (*paths, original, renamed, extra))
            self.assertEqual(labels, (str(renamed),))

    def test_status_failure_requires_fresh_artifacts(self):
        with TemporaryDirectory() as tmp:
            self.assertIsNone(dirty_source_paths(Path(tmp)))
        self.assertTrue(acceptance_source_path_requires_fresh_artifact(ROOT / "Cargo.lock", None))


class DodCliRunnerTest(unittest.TestCase):
    def test_success_preserves_message_and_exit_status(self):
        stdout, stderr = StringIO(), StringIO()
        with redirect_stdout(stdout), redirect_stderr(stderr):
            status = run_cli(_passing_api(), ["dod"])
        self.assertEqual(status, 0)
        self.assertEqual(stdout.getvalue(), "release DoD check: ok\n")
        self.assertEqual(stderr.getvalue(), "")

    def test_open_checklist_uses_printer_and_returns_failure(self):
        printed: list[tuple[str, list[str]]] = []
        api = _passing_api()
        responses = iter([["UF-001"], []])
        api["open_checklist_items"] = lambda _text: next(responses)
        api["print_open_checklist_items"] = lambda title, items: printed.append((title, items))
        stderr = StringIO()
        with redirect_stderr(stderr):
            status = run_cli(api, ["dod"])
        self.assertEqual(status, 1)
        self.assertEqual(printed, [("open user-feedback item(s)", ["UF-001"])])
        self.assertIn("release DoD is not satisfied", stderr.getvalue())


def _passing_api() -> dict[str, object]:
    api: defaultdict[str, object] = defaultdict(lambda: lambda *_args, **_kwargs: [])
    api.update(
        acceptance_evidence=lambda _text: {},
        effective_justfile_text=lambda _path: "",
        handoff_feedback_ledger_text=lambda: "",
        open_checklist_items=lambda _text: [],
        print_open_checklist_items=lambda _title, _items: None,
        storybook_acceptance_errors=lambda *_args, **_kwargs: [],
    )
    return api
