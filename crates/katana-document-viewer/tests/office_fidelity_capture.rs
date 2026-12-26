use image::RgbaImage;
use katana_document_viewer::{
    DocumentSession, DocumentSessionCommand, DocumentSessionConfig, DocumentViewerCommand,
    DocumentViewport, OfficeDocumentFormat, OfficeDocumentSource, OfficeWorkerConfig, ViewerSource,
    ViewerSourceIdentity,
};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
#[path = "office_fidelity_capture/xlsx.rs"]
mod xlsx;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn fixture_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/fixtures/multi-format")
        .join(name)
}

fn office_source(name: &str, format: OfficeDocumentFormat) -> TestResult<ViewerSource> {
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

fn config(viewport: DocumentViewport) -> DocumentSessionConfig {
    let worker = std::env::var_os("KDV_FIDELITY_WORKER")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_kdv-office-worker")));
    DocumentSessionConfig::new(viewport).office_worker(OfficeWorkerConfig::new(worker))
}

fn output_root() -> TestResult<PathBuf> {
    let root = PathBuf::from(std::env::var("KDV_FIDELITY_OUTPUT_DIR")?);
    if root.exists() && std::fs::read_dir(&root)?.next().is_some() {
        return Err(format!(
            "fidelity output directory must be empty: {}",
            root.display()
        )
        .into());
    }
    std::fs::create_dir_all(&root)?;
    Ok(root)
}

fn write_page_png(
    page: &katana_document_viewer::DocumentPageSurfaceFrame,
    path: &Path,
) -> TestResult {
    let image = RgbaImage::from_raw(page.width, page.height, page.rgba.clone())
        .ok_or("KDV page raster does not match its declared dimensions")?;
    image.save(path)?;
    Ok(())
}

fn capture_docx(output: &Path) -> TestResult<Value> {
    let output = output.join("docx");
    std::fs::create_dir_all(&output)?;
    let mut session = DocumentSession::open(
        office_source("representative.docx", OfficeDocumentFormat::Docx)?,
        config(DocumentViewport::new(842, 595)),
    )?;
    let mut frame = session.frame()?;
    let page_count = frame.state.item_count;
    if page_count == 0 {
        return Err("DOCX session returned no page labels".into());
    }
    let mut pages = Vec::with_capacity(page_count);
    for page_index in 0..page_count {
        if page_index > 0 {
            let _ = session.apply(DocumentSessionCommand::Viewer(DocumentViewerCommand::Next))?;
            frame = session.frame()?;
        }
        if frame.state.active_index != page_index {
            return Err(format!(
                "DOCX navigation did not reach page {page_index}: {}",
                frame.state.active_index
            )
            .into());
        }
        let page = frame
            .surface
            .page()
            .ok_or("DOCX frame did not expose a page surface")?;
        let file_name = format!("page-{page_index:04}.png");
        write_page_png(page, &output.join(&file_name))?;
        pages.push(json!({
            "index": page_index,
            "image": file_name,
            "width": page.width,
            "height": page.height,
            "display_width_milli": page.display_width_milli,
            "display_height_milli": page.display_height_milli,
            "content_scale": page.content_scale,
        }));
    }
    session.close();
    Ok(json!({"page_count": page_count, "pages": pages}))
}

#[test]
#[ignore = "writes KDV candidate artifacts for the external Office fidelity harness"]
fn capture_representative_office_fidelity_candidate() -> TestResult {
    let root = output_root()?;
    let capture = json!({
        "schema_version": 1,
        "docx": capture_docx(&root)?,
        "xlsx": xlsx::capture_xlsx()?,
    });
    std::fs::write(
        root.join("candidate.json"),
        serde_json::to_vec_pretty(&capture)?,
    )?;
    Ok(())
}
