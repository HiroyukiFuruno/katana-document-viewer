use katana_document_viewer::{
    DocumentSession, DocumentSessionError, DocumentViewport, OfficeDocumentFormat,
    OfficeDocumentSource, OfficeWorkerCancellation, OfficeWorkerConfig, ViewerSourceIdentity,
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
        let finished = AtomicBool::new(false);
        let ready = Barrier::new(2);
        let mut processes = System::new()?;
        assert_eq!(workers(&mut processes), baseline);
        let result = thread::scope(|scope| {
            let monitor = scope.spawn(|| {
                let deadline = Instant::now() + Duration::from_secs(45);
                ready.wait();
                while !finished.load(Ordering::Acquire) && Instant::now() < deadline {
                    if let Some(pid) = workers(&mut processes).difference(&baseline).next() {
                        token.cancel();
                        return Some(*pid);
                    }
                    thread::yield_now();
                }
                None
            });
            ready.wait();
            let result = DocumentSession::open_office_with_cancellation(
                document,
                worker.clone(),
                viewport,
                &token,
            );
            finished.store(true, Ordering::Release);
            assert!(
                monitor.join().is_ok_and(|pid| pid.is_some()),
                "worker PID was not observed during {name} open: {:?}",
                result.as_ref().err()
            );
            result
        });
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
    Ok(())
}
