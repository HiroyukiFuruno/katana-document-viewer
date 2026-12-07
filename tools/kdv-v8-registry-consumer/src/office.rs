use katana_document_viewer::{
    DocumentSession, DocumentSessionError, DocumentSurfaceKind, DocumentViewport,
    OfficeDocumentFormat, OfficeDocumentSource, OfficeWorkerCancellation, OfficeWorkerConfig,
    PersistentDocumentCache, ViewerSourceIdentity,
};

pub(super) fn verify(cache: &PersistentDocumentCache) -> Result<(), Box<dyn std::error::Error>> {
    let worker = std::env::current_exe()?
        .with_file_name(format!("kdv-office-worker{}", std::env::consts::EXE_SUFFIX));
    let config = OfficeWorkerConfig::new(worker);
    let viewport = DocumentViewport::new(640, 480);
    let token = OfficeWorkerCancellation::new();
    token.cancel();
    let result =
        DocumentSession::open_office_with_cancellation(source()?, config.clone(), viewport, &token);
    if !matches!(result, Err(DocumentSessionError::Office(error)) if error.is_open_cancelled()) {
        return Err("registry consumer did not observe Office cancellation".into());
    }
    let mut session = DocumentSession::open_office_with_conversion_cache(
        source()?,
        config,
        viewport,
        cache.clone(),
        None,
    )?;
    let frame = session.frame()?;
    if frame.surface.kind() != DocumentSurfaceKind::Page || frame.state.item_count == 0 {
        return Err("registry consumer Office first frame is missing".into());
    }
    session.close();
    if DocumentSession::resource_snapshot() != Default::default() {
        return Err("registry consumer Office resources remain after close".into());
    }
    Ok(())
}

fn source() -> std::io::Result<OfficeDocumentSource> {
    Ok(OfficeDocumentSource::new(
        ViewerSourceIdentity::new("fixture:registry-consumer.docx", "one"),
        OfficeDocumentFormat::Docx,
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        std::fs::read("fixtures/representative.docx")?,
    ))
}
