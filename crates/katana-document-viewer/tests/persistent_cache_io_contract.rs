use katana_document_viewer::{
    OfficeDocumentFormat, OfficeDocumentSource, OfficeWorkerConfig, PersistentCacheError,
    PersistentCacheOperation, PersistentDocumentCache, PersistentOfficeViewerSession,
    ViewerSourceIdentity,
};
use std::io::ErrorKind;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn presentation() -> OfficeDocumentSource {
    OfficeDocumentSource::new(
        ViewerSourceIdentity::new("private-document.pptx", "revision"),
        OfficeDocumentFormat::Pptx,
        "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        include_bytes!("../../../assets/fixtures/multi-format/representative.pptx").to_vec(),
    )
}

fn missing(
    worker: OfficeWorkerConfig,
    cache: PersistentDocumentCache,
) -> Result<PersistentCacheError, Box<dyn std::error::Error>> {
    let error = PersistentOfficeViewerSession::open(presentation(), worker, cache)
        .err()
        .ok_or("unexpected conversion success")?;
    assert!(matches!(&error, PersistentCacheError::Io(e) if e.kind() == ErrorKind::NotFound));
    assert!(!format!("{error} {error:?}").contains("private-"));
    Ok(error)
}

#[test]
fn missing_worker_is_identified_before_cache_lookup() -> TestResult {
    let directory = tempfile::tempdir()?;
    let cache = PersistentDocumentCache::new(
        directory.path().join("private-cache"),
        128 << 20,
        "fonts".into(),
    )?;
    let absent = OfficeWorkerConfig::new(directory.path().join("private-worker"));
    let error = missing(absent, cache.clone())?;
    assert_eq!(
        error.io_operation(),
        Some(PersistentCacheOperation::WorkerCheck)
    );
    assert_eq!(cache.used_bytes()?, 0);
    Ok(())
}

#[test]
fn worker_failure_is_not_a_storage_error() -> TestResult {
    let directory = tempfile::tempdir()?;
    let cache =
        PersistentDocumentCache::new(directory.path().join("cache"), 128 << 20, "fonts".into())?;
    let mut worker = OfficeWorkerConfig::new(env!("CARGO_BIN_EXE_kdv-office-worker").into());
    worker.max_output_bytes = 1;
    let result = PersistentOfficeViewerSession::open(presentation(), worker, cache.clone());
    assert!(matches!(result, Err(PersistentCacheError::Office(_))));
    assert_eq!(cache.used_bytes()?, 0);
    Ok(())
}

// Windows は使用中のルートの移動自体を拒否する。
#[cfg(unix)]
#[test]
fn distinguishes_missing_worker_from_moved_cache_root() -> TestResult {
    let directory = tempfile::tempdir()?;
    let root = directory.path().join("private-cache");
    let cache = PersistentDocumentCache::new(root.clone(), 128 << 20, "fonts".into())?;
    let absent = OfficeWorkerConfig::new(directory.path().join("private-worker"));
    let worker_error = missing(absent, cache.clone())?;
    let worker = OfficeWorkerConfig::new(env!("CARGO_BIN_EXE_kdv-office-worker").into());
    for expected in [false, true] {
        let session =
            PersistentOfficeViewerSession::open(presentation(), worker.clone(), cache.clone())?;
        assert_eq!(session.conversion_cache_hit(), expected);
    }
    std::fs::rename(&root, directory.path().join("moved"))?;
    let root_error = missing(worker.clone(), cache.clone())?;
    assert!(!root.exists());
    assert_eq!(
        worker_error.io_operation(),
        Some(PersistentCacheOperation::WorkerCheck)
    );
    assert_eq!(
        root_error.io_operation(),
        Some(PersistentCacheOperation::DirectoryCheck)
    );
    assert_ne!(worker_error.to_string(), root_error.to_string());
    std::fs::create_dir(&root)?;
    assert!(matches!(
        PersistentOfficeViewerSession::open(presentation(), worker, cache),
        Err(PersistentCacheError::UnsafeDirectory)
    ));
    Ok(())
}
