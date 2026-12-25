use katana_document_viewer::{
    OfficeWorkerConfig, OfficeWorkerError, SpreadsheetCoordinate, SpreadsheetViewerSession,
    SpreadsheetWorkerEntrypoint,
};
use std::path::PathBuf;

#[path = "xlsx_contract/fixtures.rs"]
mod fixtures;
#[path = "xlsx_contract/invalid_packages.rs"]
mod invalid_packages;
#[path = "xlsx_contract/materialization.rs"]
mod materialization;

use fixtures::{fixture, fixture_with_worksheet_xml, preflight_valid_invalid_xlsx, streaming_xlsx};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

#[test]
fn public_spreadsheet_worker_entrypoint_rejects_missing_arguments() {
    assert_eq!(64, SpreadsheetWorkerEntrypoint::run(vec!["worker".into()]));
}

fn worker_config() -> OfficeWorkerConfig {
    OfficeWorkerConfig::new(PathBuf::from(env!("CARGO_BIN_EXE_kdv-office-worker")))
}

fn external_worker_config() -> TestResult<(tempfile::TempDir, OfficeWorkerConfig)> {
    let source = PathBuf::from(env!("CARGO_BIN_EXE_kdv-office-worker"));
    #[cfg(unix)]
    let directory = tempfile::tempdir_in(source.parent().ok_or_else(|| {
        std::io::Error::other("office worker executable has no parent directory")
    })?)?;
    #[cfg(not(unix))]
    let directory = tempfile::tempdir()?;
    let nested = directory.path().join("external").join("release");
    std::fs::create_dir_all(&nested)?;
    let executable = nested.join(if cfg!(windows) {
        "kdv-office-worker.exe"
    } else {
        "kdv-office-worker"
    });
    // 並列 fork 時にコピー先の書込ハンドルが継承されると、Linux で起動が ETXTBSY になる。
    #[cfg(unix)]
    std::fs::hard_link(&source, &executable)?;
    #[cfg(not(unix))]
    let staged_executable = nested.join(if cfg!(windows) {
        "kdv-office-worker.staged.exe"
    } else {
        "kdv-office-worker.staged"
    });
    #[cfg(not(unix))]
    std::fs::copy(&source, &staged_executable)?;
    #[cfg(not(unix))]
    std::fs::rename(&staged_executable, &executable)?;
    Ok((directory, OfficeWorkerConfig::new(executable)))
}

#[test]
fn missing_spreadsheet_worker_is_a_typed_failure_without_in_process_fallback() -> TestResult {
    let result = SpreadsheetViewerSession::open(
        fixture("representative.xlsx")?,
        OfficeWorkerConfig::new(PathBuf::from("/missing/kdv-office-worker")),
    );
    let error = match result {
        Err(error) => error,
        Ok(_) => return Err("missing worker did not fail closed".into()),
    };
    assert!(matches!(error, OfficeWorkerError::WorkerUnavailable { .. }));
    Ok(())
}

#[test]
fn compatible_office_worker_fallback_preserves_spreadsheet_open_failures() -> TestResult {
    let (_directory, config) = external_worker_config()?;
    match SpreadsheetViewerSession::open(preflight_valid_invalid_xlsx()?, config) {
        Err(OfficeWorkerError::EngineFailure { stage, message }) => {
            assert_eq!("spreadsheet_open", stage, "message={message}");
        }
        Err(error) => return Err(format!("unexpected worker error: {error:?}").into()),
        Ok(_) => return Err("invalid workbook unexpectedly opened".into()),
    }
    Ok(())
}

#[test]
fn compatible_office_worker_fallback_opens_and_materializes_a_valid_workbook() -> TestResult {
    let (_directory, config) = external_worker_config()?;
    let mut session = SpreadsheetViewerSession::open(fixture("representative.xlsx")?, config)?;
    let cells = session.materialize_cells(0, vec![SpreadsheetCoordinate::new(0, 0)])?;
    assert_eq!("Quarterly performance", cells[0].display_text);
    Ok(())
}

fn worksheet_rejection(worksheet: &[u8], identity: &str) -> TestResult<String> {
    let source = fixture_with_worksheet_xml(worksheet, identity)?;
    match SpreadsheetViewerSession::open(source, worker_config()) {
        Err(OfficeWorkerError::EngineFailure { stage, message }) => {
            assert_eq!("spreadsheet_open", stage, "message={message}");
            Ok(message)
        }
        Err(error) => Err(format!("unexpected worker error: {error:?}").into()),
        Ok(_) => Err("malformed worksheet unexpectedly opened".into()),
    }
}

#[test]
fn dedicated_worker_rejects_malformed_worksheet_xml_from_a_real_xlsx() -> TestResult {
    let valid = SpreadsheetViewerSession::open(fixture("representative.xlsx")?, worker_config())?;
    assert_eq!(valid.artifact().sheet_count, 2);
    drop(valid);
    let message = worksheet_rejection(
        b"<worksheet><sheetData attr='unterminated></worksheet>",
        "malformed-worksheet-xml",
    )?;
    // XML パーサーの文言は版で変わる。KDV の分類と原因の伝達を検査する。
    let reason = message
        .strip_prefix("XLSX import failed: ")
        .ok_or(message.as_str())?;
    assert!(!reason.trim().is_empty());
    Ok(())
}

#[test]
fn dedicated_worker_rejects_a_malformed_merge_reference_from_a_real_xlsx() -> TestResult {
    let message = worksheet_rejection(
        br#"<worksheet><mergeCells><mergeCell ref="A1"/></mergeCells></worksheet>"#,
        "malformed-merge-reference",
    )?;
    assert_eq!(message, "invalid merged-cell range `A1`");
    Ok(())
}

#[test]
fn oversized_worksheet_uses_the_bounded_streaming_backend() -> TestResult {
    let mut session = SpreadsheetViewerSession::open(streaming_xlsx()?, worker_config())?;
    assert_eq!(session.artifact().sheets[0].name, "Streaming");
    let cells = session.materialize_cells(0, vec![SpreadsheetCoordinate::new(0, 0)])?;
    assert_eq!(cells[0].display_text, "streamed");
    Ok(())
}

#[cfg(windows)]
#[test]
fn windows_appcontainer_stages_an_external_worker_before_launch() -> TestResult {
    let (_directory, config) = external_worker_config()?;
    let mut session = SpreadsheetViewerSession::open(fixture("representative.xlsx")?, config)?;
    let cells = session.materialize_cells(0, vec![SpreadsheetCoordinate::new(0, 0)])?;

    assert_eq!("Quarterly performance", cells[0].display_text);
    Ok(())
}
