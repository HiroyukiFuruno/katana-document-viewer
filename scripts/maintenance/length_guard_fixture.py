"""Keep Git repository operations in the temporary file-length fixtures."""
import os
import unittest
from unittest.mock import patch

from scripts.release.git_fixture_environment import isolated_git_fixture


class LengthGuardFixture(unittest.TestCase):
    def setUp(self):
        self.enterContext(isolated_git_fixture())
        self.enterContext(patch.dict(os.environ, {
            "GIT_CONFIG_GLOBAL": os.devnull,
            "GIT_CONFIG_NOSYSTEM": "1",
            "GIT_AUTHOR_NAME": "Fixture",
            "GIT_COMMITTER_NAME": "Fixture",
            "GIT_AUTHOR_EMAIL": "fixture@example.invalid",
            "GIT_COMMITTER_EMAIL": "fixture@example.invalid",
        }))
