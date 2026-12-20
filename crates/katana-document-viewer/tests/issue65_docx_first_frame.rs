use katana_document_viewer::{
    DocumentFrame, DocumentSession, DocumentSessionConfig, DocumentViewport, OfficeDocumentFormat,
    OfficeDocumentSource, OfficeWorkerConfig, ViewerDocumentFormat, ViewerSource,
    ViewerSourceIdentity,
};
use sha2::{Digest, Sha256};
use std::{path::Path, time::Instant};

type TestResult = Result<(), Box<dyn std::error::Error>>;
const SOURCE_URI: &str = "file:///fixtures/representative.docx";

fn fixture_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/fixtures/multi-format/representative.docx")
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn worker_config() -> DocumentSessionConfig {
    let worker = std::env::var_os("KDV_ACCEPTANCE_WORKER")
        .map(Into::into)
        .unwrap_or_else(|| std::path::PathBuf::from(env!("CARGO_BIN_EXE_kdv-office-worker")));
    println!(
        "issue65 stage=worker_config executable={}",
        worker.display()
    );
    DocumentSessionConfig::new(DocumentViewport::new(640, 480))
        .office_worker(OfficeWorkerConfig::new(worker))
}

fn print_frame(
    stage: &str,
    elapsed_ms: u128,
    source_revision: &str,
    frame: &DocumentFrame,
) -> TestResult {
    assert_eq!(frame.format, ViewerDocumentFormat::Docx);
    assert!(frame.state.active_index < frame.state.item_count);
    let Some(page) = frame.surface.page() else {
        return Err(std::io::Error::other("DOCX frame must be a page").into());
    };
    assert!(page.width > 0 && page.height > 0 && page.content_scale > 0);
    println!(
        "issue65 stage={stage} status=ok source_uri={SOURCE_URI} source_revision={source_revision} elapsed_ms={elapsed_ms} format={:?} active_index={} item_count={} width={} height={} content_scale={}",
        frame.format,
        frame.state.active_index,
        frame.state.item_count,
        page.width,
        page.height,
        page.content_scale,
    );
    Ok(())
}

#[test]
#[ignore = "manual #65 cold/warm/process-restart measurement"]
fn issue65_docx_first_frame_timing() -> TestResult {
    let total_started = Instant::now();
    let read_started = Instant::now();
    let bytes = std::fs::read(fixture_path())?;
    let read_elapsed_ms = read_started.elapsed().as_millis();
    let digest = sha256_hex(&bytes);
    let source_revision = format!("sha256:{digest}");
    println!(
        "issue65 stage=read status=ok source_uri={SOURCE_URI} source_revision={source_revision} elapsed_ms={} bytes={}",
        read_elapsed_ms,
        bytes.len(),
    );

    let source = ViewerSource::Office(OfficeDocumentSource::new(
        ViewerSourceIdentity::new(SOURCE_URI, &source_revision),
        OfficeDocumentFormat::Docx,
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        bytes,
    ));

    let convert_started = Instant::now();
    let mut session = DocumentSession::open(source, worker_config())?;
    println!(
        "issue65 stage=session_open status=ok source_uri={SOURCE_URI} source_revision={source_revision} elapsed_ms={} format={:?}",
        convert_started.elapsed().as_millis(),
        session.info().format,
    );

    let first_started = Instant::now();
    let first = session.frame()?;
    let first_elapsed_ms = first_started.elapsed().as_millis();
    let total_elapsed_ms = total_started.elapsed().as_millis();
    assert_eq!(session.info().format, ViewerDocumentFormat::Docx);
    print_frame("first_frame", first_elapsed_ms, &source_revision, &first)?;
    println!(
        "issue65 stage=read_through_first_frame status=ok source_revision={source_revision} elapsed_ms={}",
        total_elapsed_ms
    );

    let second_started = Instant::now();
    let second = session.frame()?;
    let second_elapsed_ms = second_started.elapsed().as_millis();
    assert_eq!(first.surface, second.surface);
    print_frame("second_frame", second_elapsed_ms, &source_revision, &second)?;

    let close_started = Instant::now();
    session.close_in_place();
    assert!(session.is_closed());
    println!(
        "issue65 stage=close status=ok source_uri={SOURCE_URI} source_revision={source_revision} elapsed_ms={}",
        close_started.elapsed().as_millis(),
    );
    Ok(())
}

#[path = "support/issue65_docx_first_frame_compare.rs"]
mod compare;
