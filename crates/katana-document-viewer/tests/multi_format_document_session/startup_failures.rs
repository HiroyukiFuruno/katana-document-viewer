use super::support::*;

#[test]
fn unified_session_preserves_worker_startup_failures_for_office_formats() -> TestResult {
    for (name, format) in [
        ("representative.docx", OfficeDocumentFormat::Docx),
        ("representative.xlsx", OfficeDocumentFormat::Xlsx),
    ] {
        let result = DocumentSession::open(
            office_source(name, format)?,
            DocumentSessionConfig::new(DocumentViewport::new(320, 240)).office_worker(
                OfficeWorkerConfig::new(PathBuf::from("/missing/kdv-office-worker")),
            ),
        );
        assert!(matches!(result, Err(DocumentSessionError::Office(_))));
    }
    Ok(())
}

#[test]
fn unified_session_preserves_invalid_pdf_failures() {
    let source = ViewerSource::Pdf(BinaryDocumentSource::new(
        ViewerSourceIdentity::new("file:///invalid.pdf", "sha256:invalid"),
        "application/pdf",
        b"not a pdf".to_vec(),
    ));
    assert!(matches!(
        DocumentSession::open(
            source,
            DocumentSessionConfig::new(DocumentViewport::new(320, 240))
        ),
        Err(DocumentSessionError::Pdf(_))
    ));
}
