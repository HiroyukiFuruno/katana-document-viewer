use super::support::*;

#[test]
fn pdf_uses_the_unified_session_for_fit_zoom_resize_and_typed_errors() -> TestResult {
    let bytes = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/reference/katana/pdf/sample.pdf"),
    )?;
    let source = ViewerSource::Pdf(BinaryDocumentSource::new(
        ViewerSourceIdentity::new("file:///fixtures/representative.pdf", "sha256:pdf"),
        "application/pdf",
        bytes,
    ));
    let mut session = DocumentSession::open(source, config())?;
    let _resource_snapshot = DocumentSession::resource_snapshot();
    assert!(!session.is_closed());
    assert_eq!(
        "file:///fixtures/representative.pdf",
        session.info().identity.uri
    );
    assert_eq!("application/pdf", session.info().mime);
    assert_eq!(ViewerDocumentFormat::Pdf, session.info().format);
    assert_frame(
        &mut session,
        ViewerDocumentFormat::Pdf,
        DocumentSurfaceKind::Page,
    )?;

    for command in [
        DocumentSessionCommand::Viewer(DocumentViewerCommand::Fit(DocumentFitMode::Width)),
        DocumentSessionCommand::Viewer(DocumentViewerCommand::Fit(DocumentFitMode::Page)),
        DocumentSessionCommand::Viewer(DocumentViewerCommand::SetZoom(1.5)),
        DocumentSessionCommand::Surface(DocumentSurfaceCommand::Resize(DocumentViewport::new(
            900, 700,
        ))),
    ] {
        let _ = session.apply(command)?;
        assert_frame(
            &mut session,
            ViewerDocumentFormat::Pdf,
            DocumentSurfaceKind::Page,
        )?;
    }
    let state_before_rejected_command = session.frame()?.state;
    assert_eq!(
        Err(DocumentSessionError::UnsupportedCommand {
            format: ViewerDocumentFormat::Pdf,
            command: DocumentSessionCommandKind::Grid,
        }),
        session.apply(DocumentSessionCommand::Surface(
            DocumentSurfaceCommand::Grid(DocumentGridCommand::ScrollTo { x: 10, y: 20 })
        ))
    );
    assert_eq!(state_before_rejected_command, session.frame()?.state);
    assert!(matches!(
        session.apply(DocumentSessionCommand::Viewer(
            DocumentViewerCommand::JumpTo(usize::MAX)
        )),
        Err(DocumentSessionError::State(_))
    ));
    session.close_in_place();
    assert!(session.is_closed());
    assert!(matches!(
        session.apply(DocumentSessionCommand::Surface(
            DocumentSurfaceCommand::Resize(DocumentViewport::new(1, 1)),
        )),
        Err(DocumentSessionError::Office(OfficeWorkerError::Protocol { ref message }))
            if message == "document session is closed"
    ));
    assert!(matches!(
        session.frame(),
        Err(DocumentSessionError::Office(OfficeWorkerError::Protocol { ref message }))
            if message == "document session is closed"
    ));
    assert!(matches!(
        session.apply_spreadsheet_filter(SpreadsheetFilterCommand::Clear {
            sheet_index: 0,
            column: None,
        }),
        Err(DocumentSessionError::Office(OfficeWorkerError::Protocol { ref message }))
            if message == "document session is closed"
    ));
    Ok(())
}

#[test]
fn docx_and_pptx_use_the_unified_paged_session() -> TestResult {
    for (name, source_format, frame_format) in [
        (
            "representative.docx",
            OfficeDocumentFormat::Docx,
            ViewerDocumentFormat::Docx,
        ),
        (
            "representative.pptx",
            OfficeDocumentFormat::Pptx,
            ViewerDocumentFormat::Pptx,
        ),
    ] {
        let mut session = DocumentSession::open(office_source(name, source_format)?, config())?;
        assert_frame(&mut session, frame_format, DocumentSurfaceKind::Page)?;
        assert!(matches!(
            session.apply(DocumentSessionCommand::Viewer(DocumentViewerCommand::Next))?,
            DocumentSessionEvent::Viewer(_)
        ));
        assert_frame(&mut session, frame_format, DocumentSurfaceKind::Page)?;
        session.close();
    }
    Ok(())
}
