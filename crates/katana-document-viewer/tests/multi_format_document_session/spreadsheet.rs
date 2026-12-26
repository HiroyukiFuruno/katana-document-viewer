use super::support::*;

#[test]
fn xlsx_uses_the_unified_session_for_sheet_grid_and_materialization() -> TestResult {
    let mut session = DocumentSession::open(
        office_source("representative.xlsx", OfficeDocumentFormat::Xlsx)?,
        config(),
    )?;
    assert_frame(
        &mut session,
        ViewerDocumentFormat::Xlsx,
        DocumentSurfaceKind::Grid,
    )?;
    assert_eq!(ViewerDocumentFormat::Xlsx, session.info().format);
    assert!(
        session
            .apply_spreadsheet_filter(SpreadsheetFilterCommand::Candidates {
                sheet_index: 0,
                column: 0,
                limit: 8,
            })
            .is_err()
    );
    assert_eq!(
        ViewerFeatureStatus::Supported,
        session
            .info()
            .capabilities
            .status(ViewerFeature::SheetNavigation)
    );

    assert_eq!(
        DocumentSessionEvent::Grid(DocumentGridEvent::Scrolled),
        session.apply(DocumentSessionCommand::Surface(
            DocumentSurfaceCommand::Grid(DocumentGridCommand::ScrollTo { x: 40, y: 20 })
        ))?
    );
    assert_eq!(
        DocumentSessionEvent::Grid(DocumentGridEvent::SelectionChanged),
        session.apply(DocumentSessionCommand::Surface(
            DocumentSurfaceCommand::Grid(DocumentGridCommand::Navigate {
                intent: DocumentGridNavigation::Down,
                extend: false,
            })
        ))?
    );
    assert_eq!(
        DocumentSessionEvent::None,
        session.apply(DocumentSessionCommand::Surface(
            DocumentSurfaceCommand::Resize(DocumentViewport::new(800, 600))
        ))?
    );
    assert!(matches!(
        session.apply(DocumentSessionCommand::Viewer(DocumentViewerCommand::Next))?,
        DocumentSessionEvent::Viewer(_)
    ));
    assert_eq!(
        DocumentSessionEvent::Viewer(DocumentViewerEvent::CopyRequested),
        session.apply(DocumentSessionCommand::Viewer(
            DocumentViewerCommand::CopySelection
        ))?
    );
    assert_frame(
        &mut session,
        ViewerDocumentFormat::Xlsx,
        DocumentSurfaceKind::Grid,
    )?;

    for (command, kind) in [
        (
            DocumentViewerCommand::SetZoom(1.25),
            DocumentSessionCommandKind::SetZoom,
        ),
        (
            DocumentViewerCommand::Fit(DocumentFitMode::Width),
            DocumentSessionCommandKind::Fit,
        ),
        (
            DocumentViewerCommand::OpenTarget,
            DocumentSessionCommandKind::OpenTarget,
        ),
    ] {
        let state_before_rejected_command = session.frame()?.state;
        assert_eq!(
            Err(DocumentSessionError::UnsupportedCommand {
                format: ViewerDocumentFormat::Xlsx,
                command: kind,
            }),
            session.apply(DocumentSessionCommand::Viewer(command))
        );
        assert_eq!(state_before_rejected_command, session.frame()?.state);
    }
    session.close();
    Ok(())
}
