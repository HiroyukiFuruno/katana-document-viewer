use super::raster_checks::*;
use super::setup::*;

#[test]
fn docx_isolated_worker_produces_bounded_static_pages() -> TestResult {
    let mut session = OfficeStaticViewerSession::open(
        fixture("representative.docx", OfficeDocumentFormat::Docx)?,
        worker_config(),
    )?;
    let artifact = session.artifact();

    assert_eq!(OfficeDocumentFormat::Docx, artifact.format);
    assert!(artifact.item_count > 0);
    assert_eq!(artifact.item_count, artifact.items.len());
    assert_eq!(
        ViewerFeatureStatus::Supported,
        artifact.capabilities.status(ViewerFeature::PageNavigation)
    );
    assert!(format!("{session:?}").contains("OfficeStaticViewerSession"));
    let first = session.render_item(PdfPageRenderRequest::new(0, 1.0))?;
    assert!(first.surface.width > 0);
    assert!(first.surface.height > 0);
    Ok(())
}

#[test]
fn exact_katana_data_descriptor_docx_worker_generates_a_frame() -> TestResult {
    let mut session = OfficeStaticViewerSession::open(
        fixture("data-descriptor.docx", OfficeDocumentFormat::Docx)?,
        worker_config(),
    )?;
    let frame = session.render_item(PdfPageRenderRequest::new(0, 1.0))?;

    assert!(frame.surface.width > 0);
    assert!(frame.surface.height > 0);
    assert!(!frame.surface.rgba.is_empty());
    Ok(())
}

#[test]
fn pptx_isolated_worker_preserves_slide_profile_and_fallback_diagnostics() -> TestResult {
    let mut session = OfficeStaticViewerSession::open(
        fixture("representative.pptx", OfficeDocumentFormat::Pptx)?,
        worker_config(),
    )?;
    let artifact = session.artifact();

    assert_eq!(OfficeDocumentFormat::Pptx, artifact.format);
    assert!(artifact.item_count > 0);
    assert_eq!(
        ViewerFeatureStatus::Supported,
        artifact.capabilities.status(ViewerFeature::SlideNavigation)
    );
    assert!(artifact.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == ViewerDiagnosticCode::UnsupportedFeature
            && diagnostic.feature == Some(ViewerFeature::Chart)
    }));
    assert!(artifact.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == ViewerDiagnosticCode::DegradedRendering
            && diagnostic.message.to_ascii_lowercase().contains("fallback")
    }));
    let page = session.render_item(PdfPageRenderRequest::new(0, 1.0))?;
    assert_eq!((959, 540), (page.surface.width, page.surface.height));
    assert_pptx_text_layout(&page.surface.rgba, page.surface.width, page.surface.height)?;
    Ok(())
}

#[test]
fn pptx_external_hyperlink_renders_without_contacting_its_target() -> TestResult {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    listener.set_nonblocking(true)?;
    let target = format!("http://{}/document", listener.local_addr()?);
    let mut session =
        OfficeStaticViewerSession::open(pptx_with_external_hyperlink(&target)?, worker_config())?;

    let page = session.render_item(PdfPageRenderRequest::new(0, 1.0))?;
    assert_eq!((959, 540), (page.surface.width, page.surface.height));
    assert!(matches!(
        listener.accept(),
        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock
    ));
    Ok(())
}

#[test]
fn missing_worker_is_a_typed_failure_without_in_process_fallback() -> TestResult {
    assert!(matches!(
        OfficeStaticViewerSession::open(
            fixture("representative.docx", OfficeDocumentFormat::Docx)?,
            OfficeWorkerConfig::new(PathBuf::from("/missing/kdv-office-worker")),
        ),
        Err(error)
            if matches!(&error, OfficeWorkerError::WorkerUnavailable { .. })
                && error.diagnostic().code == ViewerDiagnosticCode::WorkerUnavailable
    ));
    Ok(())
}

#[test]
fn xlsx_never_routes_through_the_static_office_worker() -> TestResult {
    assert!(matches!(
        OfficeStaticViewerSession::open(
            fixture("representative.xlsx", OfficeDocumentFormat::Xlsx)?,
            worker_config(),
        ),
        Err(OfficeWorkerError::UnsupportedFormat(
            OfficeDocumentFormat::Xlsx
        ))
    ));
    Ok(())
}

#[test]
fn preflight_trace_has_one_outer_stage_and_one_root_inspection() -> TestResult {
    let output = std::process::Command::new(std::env::current_exe()?)
        .args([
            "--exact",
            "basic_worker::missing_worker_is_a_typed_failure_without_in_process_fallback",
            "--nocapture",
        ])
        .env("DEBUG", "true")
        .output()?;
    assert!(output.status.success());
    let traces = String::from_utf8(output.stderr)?;
    for stage in ["office.preflight", "office.package_inspection"] {
        let marker = format!("[KDV_TRACE] stage={stage} ");
        assert_eq!(
            traces
                .lines()
                .filter(|line| line.starts_with(&marker))
                .count(),
            1,
            "stage {stage} must be emitted once: {traces}"
        );
    }
    Ok(())
}
