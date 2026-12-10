use katana_document_viewer::{
    DocumentSession, DocumentSurfaceKind, DocumentViewport, OfficeDocumentFormat,
    OfficeDocumentSource, OfficeWorkerConfig, PersistentDocumentCache, ViewerSourceIdentity,
};
use std::{path::Path, process::Command};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn unified_office_session_reuses_conversion_after_process_restart() -> TestResult {
    let cache = tempfile::tempdir()?;
    for expect_conversion in [true, false] {
        let output = Command::new(std::env::current_exe()?)
            .args([
                "--exact",
                "cached_session_child",
                "--ignored",
                "--nocapture",
            ])
            .env("DEBUG", "true")
            .env("KDV_TEST_CONVERSION_CACHE", cache.path())
            .output()?;
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{stderr}");
        assert_eq!(
            stderr.contains("stage=office.conversion "),
            expect_conversion,
            "{stderr}"
        );
    }
    Ok(())
}

#[test]
#[ignore = "launched with an isolated host-owned cache by the parent test"]
fn cached_session_child() -> TestResult {
    let root = std::env::var_os("KDV_TEST_CONVERSION_CACHE").ok_or("missing cache directory")?;
    let cache =
        PersistentDocumentCache::new(root.into(), 128 * 1024 * 1024, "fixture-fonts".into())?;
    let identity = ViewerSourceIdentity::new("fixture:representative.docx", "1");
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/fixtures/multi-format/representative.docx");
    let source = OfficeDocumentSource::new(
        identity.clone(),
        OfficeDocumentFormat::Docx,
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        std::fs::read(fixture)?,
    );
    let mut session = DocumentSession::open_office_with_conversion_cache(
        source,
        OfficeWorkerConfig::new(env!("CARGO_BIN_EXE_kdv-office-worker").into()),
        DocumentViewport::new(640, 480),
        cache,
        None,
    )?;
    assert_eq!(session.info().identity, identity);
    let frame = session.frame()?;
    assert_eq!(frame.surface.kind(), DocumentSurfaceKind::Page);
    assert!(frame.state.item_count > 0);
    session.close();
    assert_eq!(DocumentSession::resource_snapshot(), Default::default());
    Ok(())
}
