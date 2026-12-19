"""Shared loader for the docs-gate integration test."""
import importlib.util
from pathlib import Path


SCRIPT = Path(__file__).with_name("docs_gate.py").resolve()
SPEC = importlib.util.spec_from_file_location("docs_gate_under_test", SCRIPT)
DOCS_GATE = importlib.util.module_from_spec(SPEC)
assert SPEC.loader is not None
SPEC.loader.exec_module(DOCS_GATE)
