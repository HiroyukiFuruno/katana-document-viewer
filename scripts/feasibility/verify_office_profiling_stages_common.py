"""Verify the DEBUG-only Office profiling stage contract."""
from __future__ import annotations
from pathlib import Path
ROOT = Path(__file__).resolve().parents[2]
REQUIRED_STAGES = {
    "crates/katana-document-viewer/src/multi_format/office_worker_parent.rs": (
        "office.transfer_to_worker",
        "office.conversion",
        "office.transfer_from_worker",
    ),
    "crates/katana-document-viewer/src/multi_format/office_worker_parent_preflight.rs": (
        "office.archive_intake",
        "office.package_parse",
    ),
    "crates/katana-document-viewer/src/multi_format/office_worker_process.rs": (
        "office.worker_spawn",
    ),
    "crates/katana-document-viewer/src/multi_format/office_worker_process_windows.rs": (
        "office.worker_spawn",
    ),
    "crates/katana-document-viewer/src/multi_format/office_worker_runtime.rs": (
        "office.runtime_init",
    ),
    "crates/katana-document-viewer/src/multi_format/office_worker_entrypoint.rs": (
        "office.parse_layout",
    ),
    "crates/katana-document-viewer/src/multi_format/office_static_adapter.rs": (
        "office.raster",
    ),
    "crates/katana-document-viewer/src/multi_format/document_session_paged.rs": (
        "office.frame_publication",
    ),
    "crates/katana-document-viewer/src/multi_format/spreadsheet_worker_spawn.rs": (
        "spreadsheet.worker_spawn",
    ),
    "crates/katana-document-viewer/src/multi_format/spreadsheet_worker_entrypoint.rs": (
        "spreadsheet.runtime_init",
    ),
    "crates/katana-document-viewer/src/multi_format/spreadsheet_worker_open.rs": (
        "spreadsheet.package_parse",
    ),
    "crates/katana-document-viewer/src/multi_format/spreadsheet_engine_session.rs": (
        "spreadsheet.filter_catalog",
        "spreadsheet.streaming_detection",
        "spreadsheet.sheet_artifacts",
        "spreadsheet.persisted_filters",
        "spreadsheet.streaming_open",
    ),
    "crates/katana-document-viewer/src/multi_format/spreadsheet_engine_model.rs": (
        "spreadsheet.model_import",
        "spreadsheet.model_init",
        "spreadsheet.model_evaluate",
    ),
    "crates/katana-document-viewer/src/multi_format/office_preflight_zip_entries.rs": (
        "office.zip_integrity",
    ),
    "crates/katana-document-viewer/src/multi_format/document_session_spreadsheet.rs": (
        "spreadsheet.frame_publication",
    ),
}
WINDOWS_SPREADSHEET_SPAWN = "crates/katana-document-viewer/src/multi_format/spreadsheet_worker_spawn.rs"
WINDOWS_SPREADSHEET_PROCESS = "crates/katana-document-viewer/src/multi_format/spreadsheet_worker_spawn_windows.rs"
WINDOWS_SPREADSHEET_STDERR = (
    "crates/katana-document-viewer/src/multi_format/spreadsheet_worker_spawn_windows_stderr.rs"
)
WINDOWS_OFFICE_PROCESS = "crates/katana-document-viewer/src/multi_format/office_worker_process_windows.rs"
OFFICE_PREFLIGHT_PARENT = (
    "crates/katana-document-viewer/src/multi_format/office_worker_parent_preflight.rs"
)
OFFICE_PREFLIGHT_ARCHIVE = (
    "crates/katana-document-viewer/src/multi_format/office_preflight_archive.rs"
)
OFFICE_PREFLIGHT_STAGE = 'DebugTrace::start("office.preflight")'
OFFICE_PACKAGE_INSPECTION_STAGE = 'DebugTrace::start("office.package_inspection")'
ENTRYPOINT = Path(__file__).with_name('verify-office-profiling-stages.py')
