use katana_document_viewer::{
    OfficeDocumentFormat, OfficeDocumentSource, OfficeWorkerConfig, OfficeWorkerError,
    SpreadsheetCellValue, SpreadsheetCoordinate, SpreadsheetHorizontalAlignment,
    SpreadsheetViewerSession, SpreadsheetWorkerEntrypoint, ViewerDiagnosticCode, ViewerFeature,
    ViewerFeatureStatus, ViewerSourceIdentity,
};
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use zip::write::SimpleFileOptions;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

#[test]
fn public_spreadsheet_worker_entrypoint_rejects_missing_arguments() {
    assert_eq!(64, SpreadsheetWorkerEntrypoint::run(vec!["worker".into()]));
}

fn fixture(name: &str) -> TestResult<OfficeDocumentSource> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/fixtures/multi-format")
        .join(name);
    Ok(OfficeDocumentSource::new(
        ViewerSourceIdentity::new(format!("file:///fixtures/{name}"), format!("sha256:{name}")),
        OfficeDocumentFormat::Xlsx,
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        std::fs::read(path)?,
    ))
}

fn fixture_with_worksheet_xml(
    worksheet: &[u8],
    identity: &str,
) -> TestResult<OfficeDocumentSource> {
    let mut source = fixture("representative.xlsx")?;
    source.bytes = replace_fixture_worksheet(std::mem::take(&mut source.bytes), worksheet)?;
    source.identity = ViewerSourceIdentity::new(
        format!("file:///fixtures/{identity}.xlsx"),
        format!("sha256:{identity}"),
    );
    Ok(source)
}

fn replace_fixture_worksheet(bytes: Vec<u8>, worksheet: &[u8]) -> TestResult<Vec<u8>> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes))?;
    let mut output = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let mut replaced = false;
    for index in 0..archive.len() {
        replace_fixture_entry(&mut archive, index, worksheet, &mut output, &mut replaced)?;
    }
    if !replaced {
        return Err("representative worksheet entry is missing".into());
    }
    Ok(output.finish()?.into_inner())
}

fn replace_fixture_entry(
    archive: &mut zip::ZipArchive<Cursor<Vec<u8>>>,
    index: usize,
    worksheet: &[u8],
    output: &mut zip::ZipWriter<Cursor<Vec<u8>>>,
    replaced: &mut bool,
) -> TestResult {
    let mut entry = archive.by_index(index)?;
    let name = entry.name()?.into_owned();
    let options = SimpleFileOptions::default().compression_method(entry.compression());
    if entry.is_dir() {
        output.add_directory(name, options)?;
        return Ok(());
    }
    let mut content = Vec::new();
    entry.read_to_end(&mut content)?;
    if name == "xl/worksheets/sheet1.xml" {
        content = worksheet.to_vec();
        *replaced = true;
    }
    output.start_file(name, options)?;
    output.write_all(&content)?;
    Ok(())
}

fn assert_worker_rejects_worksheet_xml(
    worksheet: &[u8],
    identity: &str,
    expected_message: &str,
) -> TestResult {
    let source = fixture_with_worksheet_xml(worksheet, identity)?;
    match SpreadsheetViewerSession::open(source, worker_config()) {
        Err(OfficeWorkerError::EngineFailure { stage, message }) => {
            assert_eq!("spreadsheet_open", stage, "message={message}");
            assert!(
                message.contains(expected_message),
                "expected {expected_message:?} in {message:?}"
            );
        }
        Err(error) => return Err(format!("unexpected worker error: {error:?}").into()),
        Ok(_) => return Err("malformed worksheet unexpectedly opened".into()),
    }
    Ok(())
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

fn preflight_valid_invalid_xlsx() -> TestResult<OfficeDocumentSource> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    writer.start_file(
        "xl/workbook.xml",
        SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated),
    )?;
    writer.write_all(b"<invalid/>")?;
    let bytes = writer.finish()?.into_inner();
    Ok(OfficeDocumentSource::new(
        ViewerSourceIdentity::new("file:///fixtures/invalid-engine.xlsx", "invalid-engine"),
        OfficeDocumentFormat::Xlsx,
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        bytes,
    ))
}

fn streaming_xlsx() -> TestResult<OfficeDocumentSource> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (name, content) in [
        (
            "xl/workbook.xml",
            r#"<workbook><sheets><sheet name="Streaming" id="r1"/></sheets></workbook>"#,
        ),
        (
            "xl/_rels/workbook.xml.rels",
            r#"<Relationships><Relationship Id="r1" Target="worksheets/sheet1.xml"/></Relationships>"#,
        ),
    ] {
        writer.start_file(name, options)?;
        writer.write_all(content.as_bytes())?;
    }
    writer.start_file("xl/worksheets/sheet1.xml", options)?;
    writer.write_all(br#"<worksheet><dimension ref="A1"/><sheetData><row r="1"><c r="A1" t="inlineStr"><is><t>streamed</t></is></c></row></sheetData>"#)?;
    let mut state = 0x1234_5678_u32;
    let mut padding = vec![0_u8; 1024 * 1024];
    for _ in 0..129 {
        for byte in &mut padding {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            *byte = b'a' + ((state >> 28) as u8);
        }
        writer.write_all(&padding)?;
    }
    writer.write_all(b"</worksheet>")?;
    let bytes = writer.finish()?.into_inner();
    Ok(OfficeDocumentSource::new(
        ViewerSourceIdentity::new("file:///fixtures/streaming.xlsx", "streaming"),
        OfficeDocumentFormat::Xlsx,
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        bytes,
    ))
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

#[test]
fn dedicated_worker_rejects_malformed_worksheet_xml_from_a_real_xlsx() -> TestResult {
    assert_worker_rejects_worksheet_xml(
        b"<worksheet><sheetData attr='unterminated></worksheet>",
        "malformed-worksheet-xml",
        "attribute value not closed",
    )
}

#[test]
fn dedicated_worker_rejects_a_malformed_merge_reference_from_a_real_xlsx() -> TestResult {
    assert_worker_rejects_worksheet_xml(
        br#"<worksheet><mergeCells><mergeCell ref="A1"/></mergeCells></worksheet>"#,
        "malformed-merge-reference",
        "invalid merged-cell range `A1`",
    )
}

#[test]
fn dedicated_worker_rejects_malformed_filter_catalog_inputs() -> TestResult {
    let cases = [
        b"not a ZIP".to_vec(),
        spreadsheet_worker_package(None, None, None)?,
        spreadsheet_worker_package(Some(b"<"), Some(b"<Relationships/>"), None)?,
        spreadsheet_worker_package(
            Some(
                br#"<workbook xmlns:r="urn:r"><sheets><sheet name="Data" r:id="r1"/></sheets></workbook>"#,
            ),
            Some(b"<Relationships/>"),
            None,
        )?,
        spreadsheet_worker_package(
            Some(
                br#"<workbook xmlns:r="urn:r"><sheets><sheet name="Data" r:id="r1"/></sheets></workbook>"#,
            ),
            None,
            None,
        )?,
        spreadsheet_worker_package(
            Some(
                br#"<workbook xmlns:r="urn:r"><sheets><sheet name="Data" r:id="r1"/></sheets></workbook>"#,
            ),
            Some(b"<"),
            None,
        )?,
        fixture_with_worksheet_xml(
            b"<worksheet><sheetData attr='unterminated></worksheet>",
            "direct-malformed-worksheet",
        )?
        .bytes,
        fixture_with_worksheet_xml(
            br#"<worksheet><mergeCells><mergeCell ref="A1"/></mergeCells></worksheet>"#,
            "direct-malformed-merge",
        )?
        .bytes,
        fixture_with_worksheet_xml(
            br#"<worksheet><autoFilter ref="A1:C4"><filterColumn colId="0"/></autoFilter><mergeCells><mergeCell ref="A1"/></mergeCells></worksheet>"#,
            "direct-empty-filter-column-invalid-merge",
        )?
        .bytes,
        spreadsheet_worker_package(
            Some(
                br#"<workbook xmlns:r="urn:r"><sheets><sheet name="Data" r:id="r1"/></sheets></workbook>"#,
            ),
            Some(
                br#"<Relationships><Relationship Id="r1" Target="worksheets/sheet1.xml"/></Relationships>"#,
            ),
            None,
        )?,
    ];
    for bytes in cases {
        for executable in [
            env!("CARGO_BIN_EXE_kdv-spreadsheet-worker"),
            env!("CARGO_BIN_EXE_kdv-office-worker"),
        ] {
            assert_invalid_workbook_worker(&bytes, executable)?;
        }
    }
    Ok(())
}

fn assert_invalid_workbook_worker(bytes: &[u8], executable: &str) -> TestResult {
    let workspace = tempfile::tempdir()?;
    std::fs::write(workspace.path().join("input.office"), bytes)?;
    let mut command = Command::new(executable);
    command.arg("--spreadsheet").arg(workspace.path()).args([
        "1073741824",
        "30",
        "256",
        "25000000",
        "4096",
    ]);
    #[cfg(coverage)]
    let coverage_profile = direct_worker_coverage_profile(&mut command, workspace.path());
    let status = command.status()?;
    #[cfg(coverage)]
    if let Some((workspace_profile, report_profile)) = coverage_profile {
        std::fs::copy(workspace_profile, report_profile)?;
    }
    assert_eq!(Some(70), status.code(), "worker={executable}");
    Ok(())
}

#[cfg(coverage)]
fn direct_worker_coverage_profile(
    command: &mut Command,
    workspace: &Path,
) -> Option<(PathBuf, PathBuf)> {
    use std::sync::atomic::{AtomicUsize, Ordering};

    static PROFILE_SEQUENCE: AtomicUsize = AtomicUsize::new(0);
    let sequence = PROFILE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let workspace_profile = workspace.join(format!(".coverage-direct-{sequence}.profraw"));
    let mut report_profile = std::env::var_os("LLVM_PROFILE_FILE")?;
    report_profile.push(format!(
        "-direct-spreadsheet-{}-{sequence}.profraw",
        std::process::id()
    ));
    command.env("LLVM_PROFILE_FILE", &workspace_profile);
    Some((workspace_profile, PathBuf::from(report_profile)))
}

fn spreadsheet_worker_package(
    workbook: Option<&[u8]>,
    relationships: Option<&[u8]>,
    worksheet: Option<&[u8]>,
) -> TestResult<Vec<u8>> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in [
        ("xl/workbook.xml", workbook),
        ("xl/_rels/workbook.xml.rels", relationships),
        ("xl/worksheets/sheet1.xml", worksheet),
    ] {
        if let Some(bytes) = bytes {
            writer.start_file(name, SimpleFileOptions::default())?;
            writer.write_all(bytes)?;
        }
    }
    Ok(writer.finish()?.into_inner())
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

#[test]
fn xlsx_worker_exposes_neutral_sheet_geometry_and_capabilities() -> TestResult {
    let session = SpreadsheetViewerSession::open(fixture("representative.xlsx")?, worker_config())?;
    assert!(format!("{session:?}").contains("SpreadsheetViewerSession"));
    let artifact = session.artifact();
    let dashboard = &artifact.sheets[0];

    assert_eq!(2, artifact.sheet_count);
    assert_eq!("Dashboard", dashboard.name);
    assert_eq!((7, 6), (dashboard.row_count, dashboard.column_count));
    assert_eq!((3, 0), (dashboard.frozen_rows, dashboard.frozen_columns));
    assert_eq!(7, dashboard.row_tracks.len());
    assert_eq!(6, dashboard.column_tracks.len());
    assert!(!dashboard.show_grid_lines);
    assert_eq!(
        SpreadsheetCoordinate::new(0, 0),
        dashboard.merged_cells[0].anchor
    );
    assert_eq!((1, 6), {
        let merged = dashboard.merged_cells[0];
        (merged.row_span, merged.column_span)
    });
    assert_eq!(
        ViewerFeatureStatus::Supported,
        artifact.capabilities.status(ViewerFeature::FormulaValue)
    );
    for feature in [
        ViewerFeature::Chart,
        ViewerFeature::PivotTable,
        ViewerFeature::PrintLayout,
    ] {
        assert!(artifact.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == ViewerDiagnosticCode::UnsupportedFeature
                && diagnostic.feature == Some(feature)
        }));
    }
    Ok(())
}

#[test]
fn xlsx_worker_materializes_formula_style_and_conditional_formatting() -> TestResult {
    let mut session =
        SpreadsheetViewerSession::open(fixture("representative.xlsx")?, worker_config())?;
    let cells = session.materialize_cells(
        0,
        vec![
            SpreadsheetCoordinate::new(0, 0),
            SpreadsheetCoordinate::new(3, 0),
            SpreadsheetCoordinate::new(3, 4),
        ],
    )?;
    let title = &cells[0];
    let formula = &cells[2];

    assert_eq!("Quarterly performance", title.display_text);
    assert!(title.style.bold);
    assert_eq!(Some("#FFFFFF".to_owned()), title.style.font_color);
    assert_eq!(Some("#183B66".to_owned()), title.style.fill_color);
    assert_eq!(
        SpreadsheetHorizontalAlignment::Center,
        title.style.horizontal_alignment
    );
    assert_eq!(
        SpreadsheetCellValue::Text("North".to_owned()),
        cells[1].value
    );
    assert_eq!(Some("=SUM(B4:D4)".to_owned()), formula.formula);
    assert_eq!(SpreadsheetCellValue::Number(400.0), formula.value);
    assert_eq!("400", formula.display_text);
    assert!(formula.conditional_formatting.applied);
    assert!(formula.style.fill_color.is_some());
    assert_eq!(3, cells.len());
    let empty = session.materialize_cells(0, vec![SpreadsheetCoordinate::new(0, 1)])?;
    assert_eq!(SpreadsheetCellValue::Empty, empty[0].value);
    Ok(())
}

#[test]
fn xlsx_worker_bounds_materialization_without_full_grid_expansion() -> TestResult {
    let mut config = worker_config();
    config.spreadsheet_limits.max_materialized_cells = 2;
    let mut session = SpreadsheetViewerSession::open(fixture("stress-100k-cells.xlsx")?, config)?;
    let artifact = session.artifact();
    let sheet = &artifact.sheets[0];

    assert!(sheet.row_count * sheet.column_count >= 100_000);
    let cells = session.materialize_cells(
        0,
        vec![
            SpreadsheetCoordinate::new(0, 0),
            SpreadsheetCoordinate::new(sheet.row_count - 1, sheet.column_count - 1),
        ],
    )?;
    assert_eq!(2, cells.len());
    assert!(matches!(
        session.materialize_cells(
            0,
            vec![
                SpreadsheetCoordinate::new(0, 0),
                SpreadsheetCoordinate::new(0, 1),
                SpreadsheetCoordinate::new(0, 2),
            ],
        ),
        Err(OfficeWorkerError::EngineFailure {
            ref stage,
            ref message,
        }) if stage == "spreadsheet" && message.contains("materialized_cell_count")
    ));
    Ok(())
}

#[test]
fn xlsx_worker_rejects_duplicate_outside_and_wrong_format_requests() -> TestResult {
    let mut session =
        SpreadsheetViewerSession::open(fixture("representative.xlsx")?, worker_config())?;
    let duplicate = SpreadsheetCoordinate::new(0, 0);

    for coordinates in [
        vec![duplicate, duplicate],
        vec![SpreadsheetCoordinate::new(7, 0)],
    ] {
        assert!(matches!(
            session.materialize_cells(0, coordinates),
            Err(OfficeWorkerError::EngineFailure { .. })
        ));
    }
    assert!(matches!(
        session.materialize_cells(2, vec![duplicate]),
        Err(OfficeWorkerError::EngineFailure { .. })
    ));
    let mut docx = fixture("representative.xlsx")?;
    docx.format = OfficeDocumentFormat::Docx;
    assert!(matches!(
        SpreadsheetViewerSession::open(docx, worker_config()),
        Err(OfficeWorkerError::UnsupportedFormat(
            OfficeDocumentFormat::Docx
        ))
    ));
    Ok(())
}

#[test]
fn xlsx_worker_rejects_engine_import_and_workbook_resource_limits() -> TestResult {
    assert!(matches!(
        SpreadsheetViewerSession::open(preflight_valid_invalid_xlsx()?, worker_config()),
        Err(OfficeWorkerError::EngineFailure {
            ref stage,
            ..
        }) if stage == "spreadsheet_open"
    ));

    let mut sheet_limit = worker_config();
    sheet_limit.spreadsheet_limits.max_sheets = 1;
    assert!(matches!(
        SpreadsheetViewerSession::open(fixture("representative.xlsx")?, sheet_limit),
        Err(OfficeWorkerError::EngineFailure { .. })
    ));

    let mut cell_limit = worker_config();
    cell_limit.spreadsheet_limits.max_logical_cells = 1;
    assert!(matches!(
        SpreadsheetViewerSession::open(fixture("representative.xlsx")?, cell_limit),
        Err(OfficeWorkerError::EngineFailure { .. })
    ));
    Ok(())
}
