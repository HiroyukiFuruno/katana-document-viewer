"""Windows Job Object helpers for owning a scoped Cargo process tree.

The cleanup worker assigns the Cargo process before releasing its start gate.
Consequently, closing the Job Object is sufficient to terminate Cargo and every
descendant without relying on a process-name search or a race-prone enumeration.
"""

from __future__ import annotations

import ctypes
import sys
from ctypes import wintypes
from typing import Any


_JOB_OBJECT_EXTENDED_LIMIT_INFORMATION = 9
_JOB_OBJECT_BASIC_ACCOUNTING_INFORMATION = 1
_JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE = 0x0000_2000
_JOB_OBJECT_QUERY = 0x0004
_PROCESS_QUERY_LIMITED_INFORMATION = 0x1000
_SYNCHRONIZE = 0x0010_0000
_ERROR_FILE_NOT_FOUND = 2
_ERROR_INVALID_PARAMETER = 87
_WAIT_OBJECT_0 = 0
_WAIT_TIMEOUT = 258
_STILL_ACTIVE = 259


class _IoCounters(ctypes.Structure):
    _fields_ = [
        ("read_operations", wintypes.ULARGE_INTEGER),
        ("write_operations", wintypes.ULARGE_INTEGER),
        ("other_operations", wintypes.ULARGE_INTEGER),
        ("read_bytes", wintypes.ULARGE_INTEGER),
        ("write_bytes", wintypes.ULARGE_INTEGER),
        ("other_bytes", wintypes.ULARGE_INTEGER),
    ]


class _BasicLimitInformation(ctypes.Structure):
    _fields_ = [
        ("per_process_user_time", wintypes.LARGE_INTEGER),
        ("per_job_user_time", wintypes.LARGE_INTEGER),
        ("limit_flags", wintypes.DWORD),
        ("minimum_working_set_size", ctypes.c_size_t),
        ("maximum_working_set_size", ctypes.c_size_t),
        ("active_process_limit", wintypes.DWORD),
        ("affinity", ctypes.c_size_t),
        ("priority_class", wintypes.DWORD),
        ("scheduling_class", wintypes.DWORD),
    ]


class _ExtendedLimitInformation(ctypes.Structure):
    _fields_ = [
        ("basic_limit_information", _BasicLimitInformation),
        ("io_info", _IoCounters),
        ("process_memory_limit", ctypes.c_size_t),
        ("job_memory_limit", ctypes.c_size_t),
        ("peak_process_memory_used", ctypes.c_size_t),
        ("peak_job_memory_used", ctypes.c_size_t),
    ]


class _BasicAccountingInformation(ctypes.Structure):
    _fields_ = [
        ("total_user_time", wintypes.LARGE_INTEGER),
        ("total_kernel_time", wintypes.LARGE_INTEGER),
        ("this_period_total_user_time", wintypes.LARGE_INTEGER),
        ("this_period_total_kernel_time", wintypes.LARGE_INTEGER),
        ("total_page_fault_count", wintypes.DWORD),
        ("total_processes", wintypes.DWORD),
        ("active_processes", wintypes.DWORD),
        ("total_terminated_processes", wintypes.DWORD),
    ]


def _handle(value: Any) -> ctypes.c_void_p:
    """Convert an integer or ctypes handle while rejecting NULL explicitly."""

    result = value if isinstance(value, ctypes.c_void_p) else ctypes.c_void_p(value)
    if not result.value:
        raise OSError("Windows Job Object operation received a NULL handle")
    return result


def _kernel32() -> Any:
    if sys.platform != "win32":
        raise OSError("Windows Job Objects are unavailable on this platform")

    library = ctypes.WinDLL("kernel32", use_last_error=True)
    library.CreateJobObjectW.argtypes = [ctypes.c_void_p, wintypes.LPCWSTR]
    library.CreateJobObjectW.restype = wintypes.HANDLE
    library.OpenJobObjectW.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.LPCWSTR]
    library.OpenJobObjectW.restype = wintypes.HANDLE
    library.SetInformationJobObject.argtypes = [
        wintypes.HANDLE,
        wintypes.INT,
        ctypes.c_void_p,
        wintypes.DWORD,
    ]
    library.SetInformationJobObject.restype = wintypes.BOOL
    library.AssignProcessToJobObject.argtypes = [wintypes.HANDLE, wintypes.HANDLE]
    library.AssignProcessToJobObject.restype = wintypes.BOOL
    library.QueryInformationJobObject.argtypes = [
        wintypes.HANDLE,
        wintypes.INT,
        ctypes.c_void_p,
        wintypes.DWORD,
        ctypes.POINTER(wintypes.DWORD),
    ]
    library.QueryInformationJobObject.restype = wintypes.BOOL
    library.TerminateJobObject.argtypes = [wintypes.HANDLE, wintypes.UINT]
    library.TerminateJobObject.restype = wintypes.BOOL
    library.CloseHandle.argtypes = [wintypes.HANDLE]
    library.CloseHandle.restype = wintypes.BOOL
    library.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
    library.OpenProcess.restype = wintypes.HANDLE
    library.GetExitCodeProcess.argtypes = [wintypes.HANDLE, ctypes.POINTER(wintypes.DWORD)]
    library.GetExitCodeProcess.restype = wintypes.BOOL
    library.WaitForSingleObject.argtypes = [wintypes.HANDLE, wintypes.DWORD]
    library.WaitForSingleObject.restype = wintypes.DWORD
    return library


def _last_error(operation: str) -> OSError:
    error = ctypes.get_last_error()
    return ctypes.WinError(error, operation)


def create_job(name: str | None = None) -> ctypes.c_void_p:
    """Create a named or unnamed Job Object with kill-on-close semantics."""

    library = _kernel32()
    job = library.CreateJobObjectW(None, name)
    if not job:
        raise _last_error("CreateJobObjectW")

    limits = _ExtendedLimitInformation()
    limits.basic_limit_information.limit_flags = _JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
    if not library.SetInformationJobObject(
        job,
        _JOB_OBJECT_EXTENDED_LIMIT_INFORMATION,
        ctypes.byref(limits),
        ctypes.sizeof(limits),
    ):
        error = _last_error("SetInformationJobObject")
        library.CloseHandle(job)
        raise error
    return job


def assign(job: ctypes.c_void_p, process_handle: Any) -> None:
    """Assign an already-open process handle to ``job``."""

    library = _kernel32()
    if not library.AssignProcessToJobObject(_handle(job), _handle(process_handle)):
        raise _last_error("AssignProcessToJobObject")


def _active_processes(library: Any, job: ctypes.c_void_p) -> int:
    info = _BasicAccountingInformation()
    returned = wintypes.DWORD()
    if not library.QueryInformationJobObject(
        _handle(job),
        _JOB_OBJECT_BASIC_ACCOUNTING_INFORMATION,
        ctypes.byref(info),
        ctypes.sizeof(info),
        ctypes.byref(returned),
    ):
        raise _last_error("QueryInformationJobObject")
    return int(info.active_processes)


def active_processes(job: ctypes.c_void_p) -> int:
    """Return the number of currently active processes in ``job``."""

    return _active_processes(_kernel32(), job)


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
