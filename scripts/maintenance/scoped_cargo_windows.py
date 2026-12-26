"""Explicit Windows job-object API used by scoped-cargo."""
from __future__ import annotations
import sys
from pathlib import Path

_SCRIPT_DIR = str(Path(__file__).resolve().parent)
if _SCRIPT_DIR not in sys.path:
    sys.path.insert(0, _SCRIPT_DIR)

from scoped_cargo_windows_job_objects import create_job
from scoped_cargo_windows_job_objects import assign
from scoped_cargo_windows_job_objects import active_processes
from scoped_cargo_windows_job_lifecycle import owner_pid_exited
from scoped_cargo_windows_job_lifecycle import named_job_active
from scoped_cargo_windows_job_lifecycle import terminate
from scoped_cargo_windows_job_lifecycle import close

__all__ = [
    "create_job", "assign", "active_processes", "owner_pid_exited",
    "named_job_active", "terminate", "close",
]
