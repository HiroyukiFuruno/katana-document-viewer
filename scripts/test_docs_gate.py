"""Regression tests against real Git repositories and the actual CI/hook script."""
import os
import importlib.util
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

SCRIPT = Path(__file__).with_name('docs_gate.py').resolve()
SPEC = importlib.util.spec_from_file_location('docs_gate_under_test', SCRIPT)
DOCS_GATE = importlib.util.module_from_spec(SPEC)
assert SPEC.loader is not None
SPEC.loader.exec_module(DOCS_GATE)


class GateTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.env = os.environ.copy()
        # Git hooks export repository-specific environment; fixture must be isolated.
        for key in subprocess.check_output(['git', 'rev-parse', '--local-env-vars'], text=True).splitlines():
            self.env.pop(key, None)
        self.git('init', '-b', 'master')
        self.git('config', 'user.email', 'fixture@example.invalid')
        self.git('config', 'user.name', 'Fixture')
        (self.root/'README.md').write_text('# Original\n')
        (self.root/'LICENSE').write_text('MIT\n')
        (self.root/'code.rs').write_text('fn main() {}\n')
        (self.root/'AGENTS.md').write_text('# Rules\n')
        self.git('add', '.')
        self.git('commit', '-m', 'initial')
        self.base = self.git('rev-parse', 'HEAD')

    def git(self, *args):
        return subprocess.check_output(['git', *args], cwd=self.root, env=self.env, stderr=subprocess.DEVNULL, text=True).strip()

    def tree(self):
        return self.git('write-tree')

    def run_gate(self, *args, input=None):
        return subprocess.run([sys.executable, str(SCRIPT), *args], input=input, text=True, cwd=self.root, env=self.env, capture_output=True)

    def classify(self, ref='refs/heads/docs/update'):
        output = self.root/'ci-output'
        output.write_text('')
        self.env['GITHUB_OUTPUT'] = str(output)
        tip = self.git('commit-tree', self.tree(), '-p', self.base, '-m', 'fixture')
        result = self.run_gate('ci', self.base, tip, ref)
        return result, output.read_text()

    def docs(self, content='# New\n\n[License](LICENSE)\n'):
        (self.root/'README.md').write_text(content)
        self.git('add','README.md')

    def test_docs_and_staged_content(self):
        self.docs()
        # Unstaged invalid link must not be read or validated.
        (self.root/'README.md').write_text('# Broken\n[missing](absent.md)\n')
        result, output = self.classify()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(output, 'docs_only=true\n')
        result = self.run_gate('commit')
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_broken_link_and_markdown(self):
        for content in ['# Broken\n[bad](absent.md)\n', '# Fence\n```rust\n', '# Broken\n[bad](https://)\n', '# Broken\n[bad](LICENSE\n']:
            with self.subTest(content=content):
                self.docs(content)
                result, output = self.classify()
                self.assertNotEqual(result.returncode, 0)
                self.assertEqual(output, '')

    def test_mixed_and_config(self):
        self.docs()
        for path in ['code.rs', 'AGENTS.md', 'Cargo.toml', 'CHANGELOG.md', 'docs/release.md', 'openspec/spec.md']:
            with self.subTest(path=path):
                file = self.root/path
                file.parent.mkdir(parents=True, exist_ok=True)
                file.write_text('# Changed\n')
                self.git('add',path)
                result, output = self.classify()
                self.assertEqual(result.returncode, 0)
                self.assertEqual(output, '')
                self.git('reset','HEAD','--',path)

    def test_delete_rename_and_mode(self):
        self.git('rm','README.md')
        self.assertEqual(self.classify()[1], '')
        self.git('reset','--hard','HEAD')
        self.git('mv','README.md','README.ja.md')
        self.assertEqual(self.classify()[1], '')
        self.git('reset','--hard','HEAD')
        self.root.joinpath('README.md').chmod(0o755)
        self.git('update-index','--chmod=+x','README.md')
        self.assertEqual(self.classify()[1], '')
        self.git('reset','--hard','HEAD')
        # Stage a symlink-mode blob without requiring Windows symlink privileges.
        blob = self.git('hash-object', '-w', 'LICENSE')
        self.git('update-index', '--cacheinfo', f'120000,{blob},README.md')
        self.assertEqual(self.classify()[1], '')

    def test_release_and_empty_full(self):
        self.assertEqual(self.classify()[1], '')
        self.docs()
        self.assertEqual(self.classify('refs/heads/release/v1.0.0')[1], '')

    def test_history_change_revert_is_full(self):
        self.git('checkout', '-b', 'docs/update')
        (self.root/'code.rs').write_text('fn changed() {}\n')
        self.git('add', 'code.rs')
        self.git('commit', '-m', 'code')
        (self.root/'code.rs').write_text('fn main() {}\n')
        self.git('add', 'code.rs')
        self.docs()
        self.git('commit', '-m', 'revert and docs')
        tip = self.git('rev-parse','HEAD')
        output = self.root/'ci-output'
        output.write_text('')
        self.env['GITHUB_OUTPUT'] = str(output)
        result = self.run_gate('ci', self.base, tip, 'refs/heads/docs/update')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(output.read_text(), '')

    def test_valid_nested_and_reference_links(self):
        self.docs('# New\n\n[Parenthesized](https://example.com/p(a))\n\n[License][license]\n\n[license]: LICENSE\n')
        result, output = self.classify()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(output, 'docs_only=true\n')

    def test_full_push_rejects_unchecked_tip(self):
        self.docs()
        self.git('checkout','-b','docs/update')
        self.git('commit','-m','docs')
        tip = self.git('rev-parse','HEAD')
        self.git('checkout','master')
        update = f'refs/heads/docs/update {tip} refs/heads/release/v1.0.0 {self.base}\n'
        result = self.run_gate('push','unused',input=update)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('checked-out HEAD', result.stderr)

    def test_full_push_respects_valid_jobs_environment(self):
        update = f'refs/heads/master {self.base} refs/heads/master {self.base}\n'
        for jobs in ('1', '999', None):
            with self.subTest(jobs=jobs):
                captured = []
                old_cwd = os.getcwd()
                os.chdir(self.root)
                try:
                    with mock.patch.dict(os.environ, self.env, clear=True):
                        if jobs is None:
                            os.environ.pop('JOBS', None)
                        else:
                            os.environ['JOBS'] = jobs
                        with mock.patch.object(
                            DOCS_GATE,
                            'hook_full',
                            side_effect=lambda command: captured.append(command) or 0,
                        ):
                            result = DOCS_GATE.full_push(update.splitlines())
                finally:
                    os.chdir(old_cwd)
                self.assertEqual(result, 0)
                self.assertEqual(captured, [['just', f'JOBS={jobs or "2"}', 'check']])

    def test_full_push_rejects_unsafe_jobs_environment(self):
        for value in ('0', '-1', 'workers'):
            with self.subTest(value=value):
                update = f'refs/heads/master {self.base} refs/heads/master {self.base}\n'
                old_cwd = os.getcwd()
                os.chdir(self.root)
                try:
                    with mock.patch.dict(os.environ, {**self.env, 'JOBS': value}, clear=True):
                        with mock.patch.object(DOCS_GATE, 'hook_full') as hook:
                            result = DOCS_GATE.full_push(update.splitlines())
                finally:
                    os.chdir(old_cwd)
                self.assertNotEqual(result, 0)
                hook.assert_not_called()

    def test_existing_push_and_new_branch(self):
        self.docs()
        self.git('checkout','-b','docs/update')
        self.git('commit','-m','docs')
        tip = self.git('rev-parse','HEAD')
        update = f'refs/heads/docs/update {tip} refs/heads/docs/update {self.base}\n'
        result = self.run_gate('push','unused',input=update)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('pushed refs validated',result.stdout)
        self.git('symbolic-ref','refs/remotes/origin/HEAD','refs/remotes/origin/master')
        remote = str(self.root/'.git')
        self.git('symbolic-ref','HEAD','refs/heads/master')
        update = f'refs/heads/docs/update {tip} refs/heads/docs/update {"0"*40}\n'
        result = self.run_gate('push',remote,input=update)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('pushed refs validated',result.stdout)


if __name__ == '__main__':
    unittest.main()
