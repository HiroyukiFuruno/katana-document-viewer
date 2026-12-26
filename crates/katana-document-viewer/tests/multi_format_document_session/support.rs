pub(super) use katana_document_viewer::{
    BinaryDocumentSource, DocumentFitMode, DocumentGridCommand, DocumentGridEvent,
    DocumentGridNavigation, DocumentResourceSnapshot, DocumentSession, DocumentSessionCommand,
    DocumentSessionCommandKind, DocumentSessionConfig, DocumentSessionError, DocumentSessionEvent,
    DocumentSurfaceCommand, DocumentSurfaceKind, DocumentViewerCommand, DocumentViewerEvent,
    DocumentViewport, OfficeDocumentFormat, OfficeDocumentSource, OfficeWorkerConfig,
    OfficeWorkerError, SpreadsheetFilterCommand, ViewerDocumentFormat, ViewerFeature,
    ViewerFeatureStatus, ViewerSource, ViewerSourceIdentity,
};
pub(super) use std::{
    path::{Path, PathBuf},
    time::Instant,
};

pub(super) type TestResult = Result<(), Box<dyn std::error::Error>>;
pub(super) const SUPPLIED_PPTX_CYCLES: usize = 10;

pub(super) fn fixture_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/fixtures/multi-format")
        .join(name)
}

pub(super) fn office_source(
    name: &str,
    format: OfficeDocumentFormat,
) -> Result<ViewerSource, Box<dyn std::error::Error>> {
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
    Ok(ViewerSource::Office(OfficeDocumentSource::new(
        ViewerSourceIdentity::new(format!("file:///fixtures/{name}"), format!("sha256:{name}")),
        format,
        mime,
        std::fs::read(fixture_path(name))?,
    )))
}

pub(super) fn config() -> DocumentSessionConfig {
    let worker = std::env::var_os("KDV_ACCEPTANCE_WORKER")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_kdv-office-worker")));
    DocumentSessionConfig::new(DocumentViewport::new(640, 480))
        .office_worker(OfficeWorkerConfig::new(worker))
}

pub(super) fn acceptance_office_fixture_paths() -> Result<Vec<PathBuf>, Box<dyn std::error::Error>>
{
    let directory = PathBuf::from(std::env::var("KDV_ACCEPTANCE_FIXTURE_DIR")?);
    let requested_name = std::env::var("KDV_ACCEPTANCE_FIXTURE_NAME").ok();
    let mut paths = Vec::new();
    for entry in std::fs::read_dir(&directory)? {
        let path = entry?.path();
        let is_office = matches!(
            path.extension().and_then(|extension| extension.to_str()),
            Some("docx" | "xlsx" | "pptx")
        );
        let is_requested = requested_name.as_ref().is_none_or(|requested| {
            path.file_name().and_then(|name| name.to_str()) == Some(requested.as_str())
        });
        if is_office && is_requested {
            paths.push(path);
        }
    }
    paths.sort();
    if paths.is_empty() {
        return Err(format!("no Office fixtures found in {}", directory.display()).into());
    }
    Ok(paths)
}

pub(super) fn acceptance_office_source(
    path: &Path,
) -> Result<(ViewerSource, OfficeDocumentFormat), Box<dyn std::error::Error>> {
    let format = match path.extension().and_then(|value| value.to_str()) {
        Some("docx") => OfficeDocumentFormat::Docx,
        Some("xlsx") => OfficeDocumentFormat::Xlsx,
        Some("pptx") => OfficeDocumentFormat::Pptx,
        _ => return Err(format!("unsupported Office fixture: {}", path.display()).into()),
    };
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| format!("fixture name is not UTF-8: {}", path.display()))?;
    let source = ViewerSource::Office(OfficeDocumentSource::new(
        ViewerSourceIdentity::new(
            format!("file://{}", path.display()),
            format!("acceptance:{name}"),
        ),
        format,
        mime_for_office_format(format),
        std::fs::read(path)?,
    ));
    Ok((source, format))
}

pub(super) const fn mime_for_office_format(format: OfficeDocumentFormat) -> &'static str {
    match format {
        OfficeDocumentFormat::Docx => {
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
        }
        OfficeDocumentFormat::Xlsx => {
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
        }
        OfficeDocumentFormat::Pptx => {
            "application/vnd.openxmlformats-officedocument.presentationml.presentation"
        }
    }
}

pub(super) fn assert_pptx_source_reuse(session: &mut DocumentSession) -> TestResult {
    assert_pptx_first_frame(session)?;
    assert_pptx_source_reuse_after_first_frame(session)
}

pub(super) fn assert_pptx_first_frame(session: &mut DocumentSession) -> TestResult {
    assert_frame(
        session,
        ViewerDocumentFormat::Pptx,
        DocumentSurfaceKind::Page,
    )
}

pub(super) fn assert_pptx_source_reuse_after_first_frame(
    session: &mut DocumentSession,
) -> TestResult {
    assert_eq!(
        DocumentSessionEvent::None,
        session.apply(DocumentSessionCommand::Surface(
            DocumentSurfaceCommand::Resize(DocumentViewport::new(900, 700))
        ))?
    );
    assert_frame(
        session,
        ViewerDocumentFormat::Pptx,
        DocumentSurfaceKind::Page,
    )?;
    assert_frame(
        session,
        ViewerDocumentFormat::Pptx,
        DocumentSurfaceKind::Page,
    )
}

pub(super) fn trace_supplied_pptx_first_frame(first_frame_started: Instant) {
    if std::env::var("DEBUG")
        .ok()
        .is_some_and(|value| value.eq_ignore_ascii_case("true") || value == "1")
    {
        eprintln!(
            "[KDV_ACCEPTANCE] stage=first_frame elapsed_ms={}",
            first_frame_started.elapsed().as_millis()
        );
    }
}

pub(super) fn assert_frame(
    session: &mut DocumentSession,
    format: ViewerDocumentFormat,
    kind: DocumentSurfaceKind,
) -> TestResult {
    let frame = session.frame()?;
    assert_eq!(format, frame.format);
    assert_eq!(kind, frame.surface.kind());
    assert!(frame.state.item_count > 0);
    Ok(())
}
