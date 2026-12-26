from __future__ import annotations
import re
from pathlib import Path
from verify_office_profiling_stages_common import OFFICE_PACKAGE_INSPECTION_STAGE, OFFICE_PREFLIGHT_ARCHIVE, OFFICE_PREFLIGHT_PARENT, OFFICE_PREFLIGHT_STAGE, REQUIRED_STAGES, WINDOWS_OFFICE_PROCESS, WINDOWS_SPREADSHEET_PROCESS, WINDOWS_SPREADSHEET_SPAWN, WINDOWS_SPREADSHEET_STDERR


def office_preflight_contract_errors(root: Path) -> list[str]:
    errors: list[str] = []
    parent_path = root / OFFICE_PREFLIGHT_PARENT
    archive_path = root / OFFICE_PREFLIGHT_ARCHIVE
    if not parent_path.is_file():
        errors.append(
            f"Office preflight parent source is missing: {OFFICE_PREFLIGHT_PARENT}"
        )
        parent_source = ""
    else:
        parent_source = parent_path.read_text(encoding="utf-8")
    if parent_source.count(OFFICE_PREFLIGHT_STAGE) != 1:
        errors.append("office.preflight must have exactly one outer owner in parent preflight")

    if not archive_path.is_file():
        errors.append(f"Office archive preflight source is missing: {OFFICE_PREFLIGHT_ARCHIVE}")
        return errors
    archive_source = archive_path.read_text(encoding="utf-8")
    if OFFICE_PREFLIGHT_STAGE in archive_source:
        errors.append("archive preflight must not emit duplicate office.preflight")

    inspect_start = archive_source.find("fn inspect(")
    if inspect_start == -1:
        errors.append("Office archive inspect function is missing")
        return errors
    inspect_open = archive_source.find("{", inspect_start)
    if inspect_open == -1:
        errors.append("Office archive inspect function body is missing")
        return errors
    depth = 0
    inspect_end = -1
    for index in range(inspect_open, len(archive_source)):
        if archive_source[index] == "{":
            depth += 1
        elif archive_source[index] == "}":
            depth -= 1
            if depth == 0:
                inspect_end = index + 1
                break
    if inspect_end == -1:
        errors.append("Office archive inspect function body is unclosed")
        return errors
    inspect_body = archive_source[inspect_open:inspect_end]
    gated_stage = re.compile(
        r"(?:\(\s*depth\s*==\s*0\s*\)\s*\.then\s*\(\s*\|\|\s*"
        r"|if\s+depth\s*==\s*0\s*\{[\s\S]{0,40}?Some\s*\(\s*)"
        r"[\s\S]{0,240}?"
        r"DebugTrace::start\(\s*\"office\.package_inspection\"\s*\)"
    )
    if OFFICE_PACKAGE_INSPECTION_STAGE not in inspect_body:
        errors.append("office.package_inspection is missing from archive inspect")
    elif not gated_stage.search(inspect_body):
        errors.append("office.package_inspection must be gated by depth == 0")
    return errors


def stage_errors(root: Path) -> list[str]:
    errors: list[str] = []
    for relative, stages in REQUIRED_STAGES.items():
        path = root / relative
        if not path.is_file():
            errors.append(f"profiling stage source is missing: {relative}")
            continue
        source = path.read_text(encoding="utf-8")
        for stage in stages:
            if stage not in source:
                errors.append(f"profiling stage is missing: {stage} ({relative})")
    errors.extend(windows_contract_errors(root))
    errors.extend(office_preflight_contract_errors(root))
    return errors


def windows_contract_errors(root: Path) -> list[str]:
    errors: list[str] = []
    spreadsheet = root / WINDOWS_SPREADSHEET_SPAWN
    if spreadsheet.is_file():
        source = spreadsheet.read_text(encoding="utf-8")
        windows_start = source.find("#[cfg(windows)]\n    pub(crate) fn spawn")
        non_windows_start = source.find("#[cfg(not(windows))]", windows_start)
        stage = 'DebugTrace::start("spreadsheet.worker_spawn")'
        stage_index = source.find(stage, windows_start)
        if windows_start == -1 or stage_index == -1 or (
            non_windows_start != -1 and stage_index >= non_windows_start
        ):
            errors.append("Windows spreadsheet spawn does not emit spreadsheet.worker_spawn")
    spreadsheet_process = root / WINDOWS_SPREADSHEET_PROCESS
    if spreadsheet_process.is_file():
        source = spreadsheet_process.read_text(encoding="utf-8")
        required = (
            "let debug_enabled = super::debug_trace::DebugTrace::enabled();",
            "env: Some(worker_environment_with_trace(workspace, debug_enabled)),",
            "stdio: StdioConfig::Pipe",
            "child.stderr.take()",
            "spawn_stderr_reader(stderr, debug_enabled)",
        )
        if any(marker not in source for marker in required):
            errors.append("Windows spreadsheet DEBUG trace does not preserve worker stderr spawn")
    else:
        errors.append("Windows spreadsheet stderr spawn source is missing")
    spreadsheet_stderr = root / WINDOWS_SPREADSHEET_STDERR
    if spreadsheet_stderr.is_file():
        source = spreadsheet_stderr.read_text(encoding="utf-8")
        required = (
            "forward_debug_stderr(&mut source)",
            "forward_stderr_chunks(source, |chunk| {",
            "std::io::stderr().lock()",
            "std::io::sink()",
        )
        if any(marker not in source for marker in required):
            errors.append("Windows spreadsheet DEBUG trace does not drain and forward worker stderr")
        long_lived_lock = (
            "let mut parent_stderr = std::io::stderr().lock();\n"
            "        forward_stderr(&mut source, &mut parent_stderr);"
        )
        if long_lived_lock in source:
            errors.append("Windows spreadsheet DEBUG stderr relay retains the parent lock until EOF")
    else:
        errors.append("Windows spreadsheet stderr relay source is missing")
    office = root / WINDOWS_OFFICE_PROCESS
    if office.is_file():
        source = office.read_text(encoding="utf-8")
        required = (
            "let debug_enabled = crate::multi_format::debug_trace::DebugTrace::enabled();",
            "stdio: worker_stdio_config(debug_enabled),",
            "rappct::StdioConfig::Inherit",
            "rappct::StdioConfig::Null",
        )
        if any(marker not in source for marker in required):
            errors.append("Windows Office DEBUG trace does not preserve worker stderr")
    return errors
