from __future__ import annotations
import ctypes
from ctypes import wintypes
from scoped_cargo_windows_common import _ERROR_FILE_NOT_FOUND, _ERROR_INVALID_PARAMETER, _JOB_OBJECT_QUERY, _PROCESS_QUERY_LIMITED_INFORMATION, _STILL_ACTIVE, _SYNCHRONIZE, _WAIT_OBJECT_0
from scoped_cargo_windows_job_objects import _active_processes
from scoped_cargo_windows_job_objects import _handle
from scoped_cargo_windows_job_objects import _kernel32
from scoped_cargo_windows_job_objects import _last_error


def owner_pid_exited(pid: int) -> bool:
    """Return true only when Windows confirms that ``pid`` has exited.

    Failure to open or inspect the process is treated as still alive.  This is
    deliberately conservative because the result gates deletion of an output
    directory owned by another process.
    """

    library = _kernel32()
    if not isinstance(pid, int) or pid <= 0:
        return False
    process = library.OpenProcess(
        _PROCESS_QUERY_LIMITED_INFORMATION | _SYNCHRONIZE,
        False,
        pid,
    )
    if not process:
        # ERROR_INVALID_PARAMETER means that the PID no longer identifies a
        # process. Other failures, including access denial, are not proof.
        return ctypes.get_last_error() == _ERROR_INVALID_PARAMETER
    try:
        exit_code = wintypes.DWORD()
        if not library.GetExitCodeProcess(process, ctypes.byref(exit_code)):
            return False
        if exit_code.value != _STILL_ACTIVE:
            return True
        state = library.WaitForSingleObject(process, 0)
        return state == _WAIT_OBJECT_0
    except (OSError, ValueError, TypeError):
        return False
    finally:
        library.CloseHandle(process)


def named_job_active(name: str) -> bool:
    """Return whether a named Job Object exists and has active processes.

    A missing object is inactive. Any other open/query error is considered
    active so a caller never removes output while ownership is uncertain.
    """

    if not isinstance(name, str) or not name:
        raise ValueError("a non-empty Job Object name is required")
    library = _kernel32()
    job = library.OpenJobObjectW(_JOB_OBJECT_QUERY, False, name)
    if not job:
        return ctypes.get_last_error() != _ERROR_FILE_NOT_FOUND
    try:
        try:
            active = _active_processes(library, job) > 0
        except (OSError, ValueError, TypeError):
            active = True
    finally:
        # A close failure must not turn an uncertain object into a safe-to-
        # delete result.  Preserve the result only when the handle was closed.
        closed = bool(library.CloseHandle(job))
    return active if closed else True


def terminate(job: ctypes.c_void_p, code: int) -> None:
    """Terminate every process currently assigned to ``job``."""

    library = _kernel32()
    if not library.TerminateJobObject(_handle(job), wintypes.UINT(code)):
        raise _last_error("TerminateJobObject")


def close(job: ctypes.c_void_p) -> None:
    """Close ``job``; KILL_ON_JOB_CLOSE then terminates its process tree."""

    library = _kernel32()
    if not library.CloseHandle(_handle(job)):
        raise _last_error("CloseHandle")
