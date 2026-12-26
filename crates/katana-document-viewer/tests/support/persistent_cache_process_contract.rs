use super::*;

pub(super) fn invalidation_contract(cache: &PersistentDocumentCache) -> TestResult {
    let mut bytes = PDF.to_vec();
    bytes.push(b'\n');
    let source = BinaryDocumentSource::new(
        ViewerSourceIdentity::new("fixture:pdf", "one"),
        "application/pdf",
        bytes,
    );
    let mut changed =
        PersistentPdfViewerSession::open(source.clone(), PdfViewerLimits::strict(), cache.clone())?;
    assert!(!changed.render_page(PdfPageRenderRequest::new(0, 0.5))?.1);
    assert!(!changed.render_page(PdfPageRenderRequest::new(0, 0.6))?.1);
    let environment = PersistentDocumentCache::new(
        cache.directory().to_path_buf(),
        128 * 1024 * 1024,
        "v2".into(),
    )?;
    let mut session =
        PersistentPdfViewerSession::open(source.clone(), PdfViewerLimits::strict(), environment)?;
    assert!(!session.render_page(PdfPageRenderRequest::new(0, 0.5))?.1);
    let mut limits = PdfViewerLimits::strict();
    limits.max_render_dimension -= 1;
    let mut session = PersistentPdfViewerSession::open(source, limits, cache.clone())?;
    assert!(!session.render_page(PdfPageRenderRequest::new(0, 0.5))?.1);
    Ok(())
}

pub(super) fn corrupt_artifact(cache: &PersistentDocumentCache) -> TestResult {
    let entry = std::fs::read_dir(cache.directory())?
        .find_map(|entry| {
            let entry = entry.ok()?;
            (entry.file_name() != ".lock").then_some(entry)
        })
        .ok_or("missing cache artifact")?;
    let mut bytes = std::fs::read(entry.path())?;
    let last = bytes.last_mut().ok_or("empty cache artifact")?;
    *last ^= 1;
    std::fs::write(entry.path(), bytes)?;
    Ok(())
}
