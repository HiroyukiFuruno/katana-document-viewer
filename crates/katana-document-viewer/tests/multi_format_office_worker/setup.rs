pub(super) use katana_document_viewer::{
    OfficeDocumentFormat, OfficeDocumentSource, OfficePreflightError, OfficeStaticViewerSession,
    OfficeWorkerConfig, OfficeWorkerEntrypoint, OfficeWorkerError, PdfPageRenderRequest,
    PdfViewerError, ViewerDiagnosticCode, ViewerFeature, ViewerFeatureStatus, ViewerSourceIdentity,
};
pub(super) use std::ffi::OsString;
pub(super) use std::io::{Cursor, Read, Write};
pub(super) use std::net::TcpListener;
pub(super) use std::ops::Range;
pub(super) use std::path::{Path, PathBuf};
pub(super) use std::time::Duration;
pub(super) use zip::write::SimpleFileOptions;

pub(super) type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

pub(super) const MAX_GLYPH_FRAGMENT_GAP_ROWS: u32 = 2;
pub(super) const JAPANESE_BAND_PADDING_ROWS: u32 = 2;
pub(super) const MIN_WORD_GAP_COLUMNS: u32 = 3;

pub(super) fn fixture(
    name: &str,
    format: OfficeDocumentFormat,
) -> TestResult<OfficeDocumentSource> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/fixtures/multi-format")
        .join(name);
    let bytes = std::fs::read(path)?;
    Ok(OfficeDocumentSource::new(
        ViewerSourceIdentity::new(format!("file:///fixtures/{name}"), format!("sha256:{name}")),
        format,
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
        },
        bytes,
    ))
}

pub(super) fn worker_config() -> OfficeWorkerConfig {
    OfficeWorkerConfig::new(PathBuf::from(env!("CARGO_BIN_EXE_kdv-office-worker")))
}

pub(super) fn pptx_with_external_hyperlink(target: &str) -> TestResult<OfficeDocumentSource> {
    let mut source = fixture("representative.pptx", OfficeDocumentFormat::Pptx)?;
    let mut archive = zip::ZipArchive::new(Cursor::new(source.bytes.as_slice()))?;
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let mut relationship_added = false;
    let mut hyperlink_referenced = false;

    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        let name = entry.name()?.into_owned();
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes)?;
        if name == "ppt/slides/_rels/slide1.xml.rels" {
            let relationships = String::from_utf8(bytes)?;
            let relationship = format!(
                r#"<Relationship Id="rIdKatanaExternalLink" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink" Target="{target}" TargetMode="External"/>"#
            );
            let rewritten = relationships.replacen(
                "</Relationships>",
                &format!("{relationship}</Relationships>"),
                1,
            );
            if rewritten == relationships {
                return Err("PPTX fixture is missing the relationship terminator".into());
            }
            bytes = rewritten.into_bytes();
            relationship_added = true;
        }
        if name == "ppt/slides/slide1.xml" {
            let slide = String::from_utf8(bytes)?;
            let rewritten = slide.replacen(
                "<a:r><a:t>Presentation layout reference</a:t>",
                "<a:r><a:rPr><a:hlinkClick r:id=\"rIdKatanaExternalLink\"/></a:rPr><a:t>Presentation layout reference</a:t>",
                1,
            );
            if rewritten == slide {
                return Err("PPTX fixture is missing the hyperlink text run".into());
            }
            bytes = rewritten.into_bytes();
            hyperlink_referenced = true;
        }
        writer.start_file(
            name,
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated),
        )?;
        writer.write_all(&bytes)?;
    }

    if !relationship_added {
        return Err("PPTX fixture is missing slide1 relationships".into());
    }
    if !hyperlink_referenced {
        return Err("PPTX fixture is missing slide1 text content".into());
    }
    source.bytes = writer.finish()?.into_inner();
    Ok(source)
}

#[cfg(unix)]
pub(super) fn worker_script(body: &str) -> TestResult<(tempfile::TempDir, PathBuf)> {
    use std::os::unix::fs::PermissionsExt;

    let directory = tempfile::tempdir()?;
    let path = directory.path().join("worker");
    std::fs::write(&path, format!("#!/bin/sh\nset -eu\n{body}\n"))?;
    let mut permissions = std::fs::metadata(&path)?.permissions();
    permissions.set_mode(0o700);
    std::fs::set_permissions(&path, permissions)?;
    Ok((directory, path))
}
