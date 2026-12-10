use katana_document_viewer::{
    DocumentSession, DocumentSessionError, DocumentViewport, OfficeDocumentFormat,
    OfficeDocumentSource, OfficeWorkerCancellation, OfficeWorkerConfig, PersistentDocumentCache,
    ViewerSourceIdentity,
};
use std::path::Path;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn source(name: &str, format: OfficeDocumentFormat) -> std::io::Result<OfficeDocumentSource> {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/fixtures/multi-format")
        .join(name);
    let mime = match format {
        OfficeDocumentFormat::Docx => {
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
        }
        OfficeDocumentFormat::Xlsx => {
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
        }
        OfficeDocumentFormat::Pptx => {
            "application/vnd.openxmlformats-officedocument.presentationml.presentation"
        }
    };
    Ok(OfficeDocumentSource::new(
        ViewerSourceIdentity::new(name, "fixture"),
        format,
        mime,
        std::fs::read(fixture)?,
    ))
}

#[test]
fn uncancelled_office_sessions_open_and_cached_conversion_reopens() -> TestResult {
    let worker = OfficeWorkerConfig::new(env!("CARGO_BIN_EXE_kdv-office-worker").into());
    let viewport = DocumentViewport::new(400, 300);
    let token = OfficeWorkerCancellation::new();
    for (name, format) in [
        ("representative.docx", OfficeDocumentFormat::Docx),
        ("representative.xlsx", OfficeDocumentFormat::Xlsx),
    ] {
        let mut session = DocumentSession::open_office_with_cancellation(
            source(name, format)?,
            worker.clone(),
            viewport,
            &token,
        )?;
        assert!(session.frame()?.state.item_count > 0);
        session.close();
    }
    let directory = tempfile::tempdir()?;
    let cache = PersistentDocumentCache::new(
        directory.path().to_path_buf(),
        128 * 1024 * 1024,
        "fixture-fonts".into(),
    )?;
    for _ in 0..2 {
        let mut session = DocumentSession::open_office_with_conversion_cache(
            source("representative.docx", OfficeDocumentFormat::Docx)?,
            worker.clone(),
            viewport,
            cache.clone(),
            Some(&token),
        )?;
        assert!(session.frame()?.state.item_count > 0);
        session.close();
    }
    Ok(())
}

#[test]
fn cancellable_open_reports_overlapping_spreadsheet_merges() -> TestResult {
    use std::io::{Cursor, Read, Write};
    let mut document = source("representative.xlsx", OfficeDocumentFormat::Xlsx)?;
    let mut archive = zip::ZipArchive::new(Cursor::new(&document.bytes))?;
    let mut output = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..archive.len() {
        let mut file = archive.by_index(index)?;
        let name = file.name()?.into_owned();
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        if name == "xl/worksheets/sheet1.xml" {
            let xml = String::from_utf8(bytes)?;
            let original = r#"<mergeCells count="1"><mergeCell ref="A1:F1"/></mergeCells>"#;
            assert!(xml.contains(original));
            bytes = xml.replace(original, r#"<mergeCells count="2"><mergeCell ref="C3:D4"/><mergeCell ref="D4:E5"/></mergeCells>"#).into_bytes();
        }
        output.start_file(name, zip::write::SimpleFileOptions::default())?;
        output.write_all(&bytes)?;
    }
    drop(archive);
    document.bytes = output.finish()?.into_inner();
    let token = OfficeWorkerCancellation::new();
    let result = DocumentSession::open_office_with_cancellation(
        document,
        OfficeWorkerConfig::new(env!("CARGO_BIN_EXE_kdv-office-worker").into()),
        DocumentViewport::new(400, 300),
        &token,
    );
    assert!(matches!(result, Err(DocumentSessionError::Surface(_))));
    Ok(())
}

#[test]
fn cached_office_open_rejects_spreadsheet_input() -> TestResult {
    let directory = tempfile::tempdir()?;
    let cache = PersistentDocumentCache::new(
        directory.path().to_path_buf(),
        128 * 1024 * 1024,
        "fixture-fonts".into(),
    )?;
    let token = OfficeWorkerCancellation::new();
    let result = DocumentSession::open_office_with_conversion_cache(
        source("representative.xlsx", OfficeDocumentFormat::Xlsx)?,
        OfficeWorkerConfig::new(env!("CARGO_BIN_EXE_kdv-office-worker").into()),
        DocumentViewport::new(400, 300),
        cache,
        Some(&token),
    );
    assert!(matches!(
        result,
        Err(katana_document_viewer::PersistentCacheError::Office(
            katana_document_viewer::OfficeWorkerError::UnsupportedFormat(
                OfficeDocumentFormat::Xlsx
            )
        ))
    ));
    Ok(())
}
