"""Windows Job Object helpers for owning a scoped Cargo process tree.

The cleanup worker assigns the Cargo process before releasing its start gate.
Consequently, closing the Job Object is sufficient to terminate Cargo and every
descendant without relying on a process-name search or a race-prone enumeration.
"""
from __future__ import annotations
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
