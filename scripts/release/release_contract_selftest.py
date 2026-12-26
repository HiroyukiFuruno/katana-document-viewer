"""Run the complete release-contract self-test suite."""

from __future__ import annotations

from release_contract_selftest_core import self_test_foundation, self_test_multi_format
from release_contract_selftest_publish import self_test_publish_and_lock
from release_contract_selftest_workflows import self_test_workflows


def self_test() -> None:
    self_test_foundation()
    workspace_manifest = self_test_multi_format()
    self_test_workflows()
    self_test_publish_and_lock(workspace_manifest)
