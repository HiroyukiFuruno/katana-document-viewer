use super::sha256_hex;
use super::{
    DocumentFrame, DocumentSession, DocumentSessionConfig, DocumentViewport, OfficeDocumentFormat,
    OfficeDocumentSource, OfficeWorkerConfig, SOURCE_URI, TestResult, ViewerSource,
    ViewerSourceIdentity, fixture_path,
};
use katana_document_viewer::PersistentDocumentCache;
use std::time::Instant;

type FrameResult = Result<DocumentFrame, Box<dyn std::error::Error>>;

fn measure(label: &str, variable: &str) -> FrameResult {
    let worker =
        OfficeWorkerConfig::new(std::env::var_os(variable).ok_or("missing worker")?.into());
    let viewport = DocumentViewport::new(640, 480);
    let start = Instant::now();
    let bytes = std::fs::read(fixture_path())?;
    let revision = format!("sha256:{}", sha256_hex(&bytes));
    let source = OfficeDocumentSource::new(
        ViewerSourceIdentity::new(SOURCE_URI, &revision),
        OfficeDocumentFormat::Docx,
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        bytes,
    );
    let acquired = start.elapsed();
    let mut initialized = acquired;
    let mut session = if label == "cache" {
        let root = std::env::var_os("KDV_ISSUE65_COMPARE_CACHE").ok_or("missing cache root")?;
        let cache = PersistentDocumentCache::new(root.into(), 128 << 20, "fixture-fonts".into())?;
        assert_eq!(cache.used_bytes()?, 0);
        initialized = start.elapsed();
        DocumentSession::open_office_with_conversion_cache(source, worker, viewport, cache, None)?
    } else {
        let config = DocumentSessionConfig::new(viewport).office_worker(worker);
        DocumentSession::open(ViewerSource::Office(source), config)?
    };
    let opened = start.elapsed();
    let frame = session.frame()?;
    let ready = start.elapsed();
    session.close_in_place();
    assert!(session.is_closed());
    let page = frame.surface.page().ok_or("missing DOCX frame")?;
    let digest = sha256_hex(&page.rgba);
    println!(
        "issue65 compare={label} stage=frame read_us={} init_us={} open_us={} frame_us={} total_us={} source_revision={revision} rgba_sha256={digest} width={} height={} rgba_bytes={}",
        acquired.as_micros(),
        (initialized - acquired).as_micros(),
        (opened - initialized).as_micros(),
        (ready - opened).as_micros(),
        ready.as_micros(),
        page.width,
        page.height,
        page.rgba.len()
    );
    Ok(frame)
}

#[test]
#[ignore = "manual #65 direct versus conversion-cache comparison"]
fn issue65_docx_first_frame_compare_cache() -> TestResult {
    let direct = || measure("direct", "KDV_ACCEPTANCE_DIRECT_WORKER");
    let cached = || measure("cache", "KDV_ACCEPTANCE_CACHE_WORKER");
    let (first, second) = match std::env::var("KDV_ISSUE65_COMPARE_ORDER")?.as_str() {
        "direct-first" => (direct()?, cached()?),
        "cache-first" => (cached()?, direct()?),
        _ => return Err("unexpected comparison order".into()),
    };
    assert!(first == second, "direct and cached DOCX frames differ");
    Ok(())
}
