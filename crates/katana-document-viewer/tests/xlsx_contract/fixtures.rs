use super::TestResult;
use katana_document_viewer::{OfficeDocumentFormat, OfficeDocumentSource, ViewerSourceIdentity};
use std::io::{Cursor, Read, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;

pub(super) fn fixture(name: &str) -> TestResult<OfficeDocumentSource> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/fixtures/multi-format")
        .join(name);
    Ok(OfficeDocumentSource::new(
        ViewerSourceIdentity::new(format!("file:///fixtures/{name}"), format!("sha256:{name}")),
        OfficeDocumentFormat::Xlsx,
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        std::fs::read(path)?,
    ))
}

pub(super) fn fixture_with_worksheet_xml(
    worksheet: &[u8],
    identity: &str,
) -> TestResult<OfficeDocumentSource> {
    let mut source = fixture("representative.xlsx")?;
    source.bytes = replace_fixture_worksheet(std::mem::take(&mut source.bytes), worksheet)?;
    source.identity = ViewerSourceIdentity::new(
        format!("file:///fixtures/{identity}.xlsx"),
        format!("sha256:{identity}"),
    );
    Ok(source)
}

fn replace_fixture_worksheet(bytes: Vec<u8>, worksheet: &[u8]) -> TestResult<Vec<u8>> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes))?;
    let mut output = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let mut replaced = false;
    for index in 0..archive.len() {
        replace_fixture_entry(&mut archive, index, worksheet, &mut output, &mut replaced)?;
    }
    if !replaced {
        return Err("representative worksheet entry is missing".into());
    }
    Ok(output.finish()?.into_inner())
}

fn replace_fixture_entry(
    archive: &mut zip::ZipArchive<Cursor<Vec<u8>>>,
    index: usize,
    worksheet: &[u8],
    output: &mut zip::ZipWriter<Cursor<Vec<u8>>>,
    replaced: &mut bool,
) -> TestResult {
    let mut entry = archive.by_index(index)?;
    let name = entry.name()?.into_owned();
    let options = SimpleFileOptions::default().compression_method(entry.compression());
    if entry.is_dir() {
        output.add_directory(name, options)?;
        return Ok(());
    }
    let mut content = Vec::new();
    entry.read_to_end(&mut content)?;
    if name == "xl/worksheets/sheet1.xml" {
        content = worksheet.to_vec();
        *replaced = true;
    }
    output.start_file(name, options)?;
    output.write_all(&content)?;
    Ok(())
}

pub(super) fn preflight_valid_invalid_xlsx() -> TestResult<OfficeDocumentSource> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    writer.start_file(
        "xl/workbook.xml",
        SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated),
    )?;
    writer.write_all(b"<invalid/>")?;
    let bytes = writer.finish()?.into_inner();
    Ok(OfficeDocumentSource::new(
        ViewerSourceIdentity::new("file:///fixtures/invalid-engine.xlsx", "invalid-engine"),
        OfficeDocumentFormat::Xlsx,
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        bytes,
    ))
}

pub(super) fn streaming_xlsx() -> TestResult<OfficeDocumentSource> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (name, content) in [
        (
            "xl/workbook.xml",
            r#"<workbook><sheets><sheet name="Streaming" id="r1"/></sheets></workbook>"#,
        ),
        (
            "xl/_rels/workbook.xml.rels",
            r#"<Relationships><Relationship Id="r1" Target="worksheets/sheet1.xml"/></Relationships>"#,
        ),
    ] {
        writer.start_file(name, options)?;
        writer.write_all(content.as_bytes())?;
    }
    writer.start_file("xl/worksheets/sheet1.xml", options)?;
    writer.write_all(br#"<worksheet><dimension ref="A1"/><sheetData><row r="1"><c r="A1" t="inlineStr"><is><t>streamed</t></is></c></row></sheetData>"#)?;
    let mut state = 0x1234_5678_u32;
    let mut padding = vec![0_u8; 1024 * 1024];
    for _ in 0..129 {
        for byte in &mut padding {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            *byte = b'a' + ((state >> 28) as u8);
        }
        writer.write_all(&padding)?;
    }
    writer.write_all(b"</worksheet>")?;
    let bytes = writer.finish()?.into_inner();
    Ok(OfficeDocumentSource::new(
        ViewerSourceIdentity::new("file:///fixtures/streaming.xlsx", "streaming"),
        OfficeDocumentFormat::Xlsx,
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        bytes,
    ))
}

pub(super) fn spreadsheet_worker_package(
    workbook: Option<&[u8]>,
    relationships: Option<&[u8]>,
    worksheet: Option<&[u8]>,
) -> TestResult<Vec<u8>> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in [
        ("xl/workbook.xml", workbook),
        ("xl/_rels/workbook.xml.rels", relationships),
        ("xl/worksheets/sheet1.xml", worksheet),
    ] {
        if let Some(bytes) = bytes {
            writer.start_file(name, SimpleFileOptions::default())?;
            writer.write_all(bytes)?;
        }
    }
    Ok(writer.finish()?.into_inner())
}
