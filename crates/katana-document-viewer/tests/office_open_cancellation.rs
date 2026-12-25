use katana_document_viewer::{
    DocumentSession, DocumentSessionError, DocumentViewport, OfficeDocumentFormat,
    OfficeDocumentSource, OfficeWorkerCancellation, OfficeWorkerConfig, PersistentCacheError,
    PersistentDocumentCache, PersistentOfficeViewerSession, ViewerSourceIdentity,
};
use std::{
    collections::HashSet,
    path::Path,
    sync::{
        Barrier,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn source(name: &str, format: OfficeDocumentFormat) -> std::io::Result<OfficeDocumentSource> {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/fixtures/multi-format")
        .join(name);
    let mime = match format {
        OfficeDocumentFormat::Docx => {
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
        }
        OfficeDocumentFormat::Xlsx => {
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
        }
        OfficeDocumentFormat::Pptx => {
            "application/vnd.openxmlformats-officedocument.presentationml.presentation"
        }
    };
    Ok(OfficeDocumentSource::new(
        ViewerSourceIdentity::new(name, "fixture"),
        format,
        mime,
        std::fs::read(fixture)?,
    ))
}

fn workers(system: &mut System) -> HashSet<Pid> {
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().without_tasks(),
    );
    let parent = Some(Pid::from_u32(std::process::id()));
    system
        .processes()
        .iter()
        .filter(|(_, p)| p.parent() == parent)
        .map(|(&pid, _)| pid)
        .collect()
}

#[test]
fn cancelling_an_open_reaps_only_its_worker() -> TestResult {
    let worker = OfficeWorkerConfig::new(env!("CARGO_BIN_EXE_kdv-office-worker").into());
    let viewport = DocumentViewport::new(400, 300);
    let displayed = OfficeWorkerCancellation::new();
    let mut other = DocumentSession::open_office_with_cancellation(
        source("representative.xlsx", OfficeDocumentFormat::Xlsx)?,
        worker.clone(),
        viewport,
        &displayed,
    )?;
    assert!(other.frame()?.state.item_count > 0);
    displayed.cancel();
    assert!(other.frame()?.state.item_count > 0);
    let mut system = System::new()?;
    let baseline = workers(&mut system);
    assert_eq!(baseline.len(), 1);
    for (name, format) in [
        ("representative.docx", OfficeDocumentFormat::Docx),
        ("representative.pptx", OfficeDocumentFormat::Pptx),
        ("stress-100k-cells.xlsx", OfficeDocumentFormat::Xlsx),
    ] {
        let token = OfficeWorkerCancellation::new();
        let document = source(name, format)?;
        let result = cancel_after_spawn(&baseline, name, &token, || {
            DocumentSession::open_office_with_cancellation(
                document,
                worker.clone(),
                viewport,
                &token,
            )
        })?;
        // host側のclose/dropが重複しても、文書tokenの取消は冪等である。
        token.cancel();
        token.cancel();
        assert!(
            matches!(result,Err(DocumentSessionError::Office(ref e)) if e.is_open_cancelled()),
            "open did not report cancellation: {name}"
        );
        assert_eq!(
            workers(&mut system),
            baseline,
            "worker was not reaped: {name}"
        );
        assert!(other.frame()?.state.item_count > 0);
    }
    other.close();
    assert!(workers(&mut system).is_empty());
    // 同じテストプロセスで並列に子を起動すると、別の変換を観測してしまう。
    check_cached_reopen(worker, viewport)?;
    assert!(workers(&mut system).is_empty());
    Ok(())
}

fn cancel_after_spawn<T, E: std::fmt::Debug>(
    baseline: &HashSet<Pid>,
    name: &str,
    token: &OfficeWorkerCancellation,
    open: impl FnOnce() -> Result<T, E>,
) -> Result<Result<T, E>, Box<dyn std::error::Error>> {
    let finished = AtomicBool::new(false);
    let ready = Barrier::new(2);
    let mut processes = System::new()?;
    assert_eq!(&workers(&mut processes), baseline);
    let result = thread::scope(|scope| {
        let monitor = scope.spawn(|| {
            let deadline = Instant::now() + Duration::from_secs(45);
            ready.wait();
            while !finished.load(Ordering::Acquire) && Instant::now() < deadline {
                if let Some(pid) = workers(&mut processes).difference(baseline).next() {
                    token.cancel();
                    return Some(*pid);
                }
                thread::yield_now();
            }
            None
        });
        ready.wait();
        let result = open();
        finished.store(true, Ordering::Release);
        assert!(
            monitor.join().is_ok_and(|pid| pid.is_some()),
            "worker PID was not observed during {name} open: {:?}",
            result.as_ref().err()
        );
        result
    });
    Ok(result)
}

fn check_cached_reopen(worker: OfficeWorkerConfig, viewport: DocumentViewport) -> TestResult {
    let root = tempfile::tempdir()?;
    let cache = PersistentDocumentCache::new(root.path().join("cache"), 128 << 20, "env".into())?;
    let document = source("representative.pptx", OfficeDocumentFormat::Pptx)?;
    let open = |token: &OfficeWorkerCancellation| {
        DocumentSession::open_office_with_conversion_cache(
            document.clone(),
            worker.clone(),
            viewport,
            cache.clone(),
            Some(token),
        )
    };
    let token = OfficeWorkerCancellation::new();
    let cancelled = cancel_after_spawn(&HashSet::new(), "cached PPTX", &token, || open(&token))?;
    assert!(matches!(cancelled, Err(PersistentCacheError::Office(e)) if e.is_open_cancelled()));
    let mut reopened = open(&OfficeWorkerCancellation::new())?;
    assert!(reopened.frame()?.state.item_count > 0);
    reopened.close();
    let hit = PersistentOfficeViewerSession::open(document, worker, cache)?;
    assert!(hit.conversion_cache_hit());
    Ok(())
}
