from __future__ import annotations
import argparse
import tempfile
from pathlib import Path
from verify_office_profiling_stages_common import OFFICE_PACKAGE_INSPECTION_STAGE, OFFICE_PREFLIGHT_ARCHIVE, OFFICE_PREFLIGHT_PARENT, OFFICE_PREFLIGHT_STAGE, REQUIRED_STAGES, ROOT, WINDOWS_OFFICE_PROCESS, WINDOWS_SPREADSHEET_PROCESS, WINDOWS_SPREADSHEET_SPAWN, WINDOWS_SPREADSHEET_STDERR
from verify_office_profiling_stages_contract_validation import stage_errors


def self_test() -> None:
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        for relative, stages in REQUIRED_STAGES.items():
            path = root / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("\n".join(stages), encoding="utf-8")
        (root / OFFICE_PREFLIGHT_PARENT).write_text(
            'office.archive_intake\noffice.package_parse\n'
            'fn preflight_diagnostics() { let _trace = DebugTrace::start("office.preflight"); }',
            encoding="utf-8",
        )
        (root / OFFICE_PREFLIGHT_ARCHIVE).write_text(
            "impl Archive {\n"
            "    fn inspect(depth: usize) {\n"
            '        let _trace = (depth == 0).then(|| DebugTrace::start("office.package_inspection"));\n'
            "    }\n"
            "}\n",
            encoding="utf-8",
        )
        (root / WINDOWS_SPREADSHEET_SPAWN).write_text(
            "#[cfg(windows)]\n"
            "    pub(crate) fn spawn() { let _spawn = DebugTrace::start(\"spreadsheet.worker_spawn\"); }\n"
            "#[cfg(not(windows))]",
            encoding="utf-8",
        )
        (root / WINDOWS_SPREADSHEET_PROCESS).write_text(
            "let debug_enabled = super::debug_trace::DebugTrace::enabled();\n"
            "env: Some(worker_environment_with_trace(workspace, debug_enabled)),\n"
            "stdio: StdioConfig::Pipe\n"
            "child.stderr.take()\n"
            "spawn_stderr_reader(stderr, debug_enabled)",
            encoding="utf-8",
        )
        (root / WINDOWS_SPREADSHEET_STDERR).write_text(
            "forward_debug_stderr(&mut source)\n"
            "forward_stderr_chunks(source, |chunk| {\n"
            "std::io::stderr().lock()\n"
            "std::io::sink()",
            encoding="utf-8",
        )
        (root / WINDOWS_OFFICE_PROCESS).write_text(
            "office.worker_spawn\n"
            "let debug_enabled = crate::multi_format::debug_trace::DebugTrace::enabled();\n"
            "stdio: worker_stdio_config(debug_enabled),\n"
            "rappct::StdioConfig::Inherit\n"
            "rappct::StdioConfig::Null",
            encoding="utf-8",
        )
        assert stage_errors(root) == [], stage_errors(root)
        archive_path = root / OFFICE_PREFLIGHT_ARCHIVE
        archive_source = archive_path.read_text(encoding="utf-8")
        archive_path.write_text(
            archive_source.replace(
                'DebugTrace::start("office.package_inspection")', OFFICE_PREFLIGHT_STAGE
            ),
            encoding="utf-8",
        )
        assert any("duplicate office.preflight" in error for error in stage_errors(root))
        archive_path.write_text(archive_source, encoding="utf-8")
        parent_path = root / OFFICE_PREFLIGHT_PARENT
        parent_source = parent_path.read_text(encoding="utf-8")
        parent_path.write_text(
            parent_source.replace(OFFICE_PREFLIGHT_STAGE, ""), encoding="utf-8"
        )
        assert any("exactly one outer owner" in error for error in stage_errors(root))
        parent_path.write_text(parent_source, encoding="utf-8")
        archive_path.write_text(
            archive_source.replace("depth == 0", "depth > 0"), encoding="utf-8"
        )
        assert any("gated by depth == 0" in error for error in stage_errors(root))
        archive_path.write_text(
            archive_source.replace(OFFICE_PACKAGE_INSPECTION_STAGE, ""), encoding="utf-8"
        )
        assert any("package_inspection is missing" in error for error in stage_errors(root))
        archive_path.write_text(archive_source, encoding="utf-8")
        for relative, stages in REQUIRED_STAGES.items():
            path = root / relative
            original = path.read_text(encoding="utf-8")
            for stage in stages:
                path.write_text(original.replace(stage, "missing_stage"), encoding="utf-8")
                assert any(stage in error for error in stage_errors(root))
            path.write_text(original, encoding="utf-8")
        (root / WINDOWS_SPREADSHEET_STDERR).write_text(
            "forward_debug_stderr(&mut source)\n"
            "forward_stderr_chunks(source, |chunk| {\n"
            "std::io::stderr().lock()\n"
            "std::io::sink()\n"
            "let mut parent_stderr = std::io::stderr().lock();\n"
            "        forward_stderr(&mut source, &mut parent_stderr);",
            encoding="utf-8",
        )
        assert any(
            "retains the parent lock until EOF" in error for error in stage_errors(root)
        )
        missing_path = root / next(iter(REQUIRED_STAGES))
        missing_path.write_text("", encoding="utf-8")
        assert stage_errors(root)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        print("office profiling stage self-test passed")
        return 0
    errors = stage_errors(ROOT)
    if errors:
        for error in errors:
            print(f"office profiling stage check failed: {error}")
        return 1
    print("office profiling stage check passed")
    return 0
