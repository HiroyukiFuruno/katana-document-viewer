"""Verification receipt tests, including the case selected by the Windows CI job."""
import sys
from pathlib import Path

directory = str(Path(__file__).resolve().parent)
if directory not in sys.path:
    sys.path.insert(0, directory)

from test_verification_state_coverage_tests import CoverageCases
from test_verification_state_lifecycle_tests import LifecycleCases
from test_verification_state_process_tests import ProcessCases
from test_verification_state_signal_tests import SignalCases
from test_verification_state_support import VerificationFixture


class VerificationStateTests(
    CoverageCases, LifecycleCases, ProcessCases, SignalCases, VerificationFixture
):
    """Run each scenario against a separate repository and verification receipt."""
