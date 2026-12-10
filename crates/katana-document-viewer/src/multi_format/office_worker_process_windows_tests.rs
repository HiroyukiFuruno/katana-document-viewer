use super::super::OfficeWorkerProcess;
use super::worker_stdio_config;
use crate::multi_format::{OfficeDocumentFormat, OfficeWorkerCancellation, OfficeWorkerConfig};
use rappct::StdioConfig;

#[test]
fn debug_worker_stdio_is_inherited() {
    assert!(matches!(worker_stdio_config(true), StdioConfig::Inherit));
    assert!(matches!(worker_stdio_config(false), StdioConfig::Null));
}

#[test]
fn cancelled_run_is_rejected_before_launch() {
    let token = OfficeWorkerCancellation::new();
    token.cancel();
    let result = OfficeWorkerProcess::run(
        std::path::Path::new("missing"),
        OfficeDocumentFormat::Docx,
        &OfficeWorkerConfig::new("missing.exe".into()),
        Some(&token),
    );
    assert!(matches!(
        result,
        Err(error) if error.is_open_cancelled()
    ));
}
