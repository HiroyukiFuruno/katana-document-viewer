pub(super) use katana_document_viewer::{
    OfficeDocumentFormat, OfficeDocumentSource, OfficePackagePreflight, OfficePreflightError,
    OfficePreflightLimits, OfficeResourceLimitKind, ViewerDiagnosticCode, ViewerSourceIdentity,
};
pub(super) use std::io::{Cursor, Write};
pub(super) use zip::write::SimpleFileOptions;

pub(super) type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

pub(super) fn package(entries: &[(&str, &[u8])]) -> TestResult<Vec<u8>> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in entries {
        writer.start_file(
            *name,
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated),
        )?;
        writer.write_all(bytes)?;
    }
    Ok(writer.finish()?.into_inner())
}

pub(super) fn streaming_package(entries: &[(&str, &[u8])], zip64: bool) -> TestResult<Vec<u8>> {
    let mut writer = zip::ZipWriter::new_stream(Vec::new());
    for (name, bytes) in entries {
        let options = SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .large_file(zip64);
        writer.start_file(*name, options)?;
        writer.write_all(bytes)?;
    }
    Ok(writer.finish()?.into_inner())
}

pub(super) fn duplicate_filename_package() -> TestResult<Vec<u8>> {
    const CANONICAL: &[u8] = b"word/document.xml";
    const ALIAS: &[u8] = b"word/documenz.xml";
    let mut bytes = package(&[
        ("word/document.xml", b"<w:document/>"),
        ("word/documenz.xml", b"duplicate"),
    ])?;
    let mut replacements = 0;
    for offset in 0..=bytes.len().saturating_sub(ALIAS.len()) {
        if bytes[offset..offset + ALIAS.len()] == *ALIAS {
            bytes[offset..offset + ALIAS.len()].copy_from_slice(CANONICAL);
            replacements += 1;
        }
    }
    if replacements != 2 {
        return Err(format!("expected two ZIP filename headers, found {replacements}").into());
    }
    Ok(bytes)
}

pub(super) fn corrupt_local_header_package() -> TestResult<Vec<u8>> {
    let mut bytes = package(&[("word/document.xml", b"<w:document/>")])?;
    let name = b"word/document.xml";
    let name_offset = bytes
        .windows(name.len())
        .position(|window| window == name)
        .ok_or("document local header")?;
    bytes[name_offset - 30] = 0;
    Ok(bytes)
}

pub(super) fn corrupt_stored_entry_data() -> TestResult<Vec<u8>> {
    let name = b"word/document.xml";
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    writer.start_file(
        "word/document.xml",
        SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored),
    )?;
    writer.write_all(b"<w:document/>")?;
    let mut bytes = writer.finish()?.into_inner();
    let name_offset = bytes
        .windows(name.len())
        .position(|window| window == name)
        .ok_or("document local header")?;
    bytes[name_offset + name.len()] ^= 0xff;
    Ok(bytes)
}

pub(super) fn office(bytes: Vec<u8>, format: OfficeDocumentFormat) -> OfficeDocumentSource {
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
    OfficeDocumentSource::new(
        ViewerSourceIdentity::new("file:///fixtures/generated.office", "generated"),
        format,
        mime,
        bytes,
    )
}

pub(super) fn docx(bytes: Vec<u8>) -> OfficeDocumentSource {
    office(bytes, OfficeDocumentFormat::Docx)
}

pub(super) fn source(name: &str, format: OfficeDocumentFormat) -> TestResult<OfficeDocumentSource> {
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/fixtures/multi-format")
        .join(name);
    let bytes = std::fs::read(fixture)?;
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
        ViewerSourceIdentity::new(format!("file:///fixtures/{name}"), format!("sha256:{name}")),
        format,
        mime,
        bytes,
    ))
}
