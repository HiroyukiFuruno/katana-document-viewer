use super::support::*;

#[test]
fn representative_packages_pass_bounded_preflight() -> TestResult {
    let cases = [
        ("representative.docx", OfficeDocumentFormat::Docx),
        ("representative.xlsx", OfficeDocumentFormat::Xlsx),
        ("representative.pptx", OfficeDocumentFormat::Pptx),
    ];

    for (name, format) in cases {
        let report = OfficePackagePreflight::inspect(
            &source(name, format)?,
            OfficePreflightLimits::strict(),
        )?;
        assert!(report.entry_count > 0);
        assert!(report.total_uncompressed_bytes > 0);
        assert_eq!(0, report.external_relationship_count);
    }
    Ok(())
}

#[test]
fn data_descriptor_packages_pass_bounded_preflight_for_each_office_format() -> TestResult {
    let cases = [
        (
            OfficeDocumentFormat::Docx,
            "word/document.xml",
            b"<w:document/>".as_slice(),
        ),
        (
            OfficeDocumentFormat::Xlsx,
            "xl/workbook.xml",
            b"<workbook/>".as_slice(),
        ),
        (
            OfficeDocumentFormat::Pptx,
            "ppt/presentation.xml",
            b"<p:presentation/>".as_slice(),
        ),
    ];

    for (format, main_part, payload) in cases {
        let bytes = streaming_package(&[(main_part, payload)], false)?;
        let flags = u16::from_le_bytes([bytes[6], bytes[7]]);
        assert_ne!(0, flags & (1 << 3), "fixture must use a data descriptor");
        let report = OfficePackagePreflight::inspect(
            &office(bytes, format),
            OfficePreflightLimits::strict(),
        )?;
        assert_eq!(1, report.entry_count);
    }
    Ok(())
}

#[test]
fn exact_katana_data_descriptor_docx_passes_bounded_preflight() -> TestResult {
    let bytes = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/fixtures/multi-format/data-descriptor.docx"),
    )?;
    let report =
        OfficePackagePreflight::inspect(&docx(bytes.clone()), OfficePreflightLimits::strict())?;
    assert_eq!(20, report.entry_count);

    let mut archive = zip::ZipArchive::new(Cursor::new(bytes.as_slice()))?;
    assert_eq!(20, archive.len());
    let mut document_sizes = None;
    for index in 0..archive.len() {
        let (name, header_start, compressed_size, uncompressed_size) = {
            let entry = archive.by_index(index)?;
            (
                entry.name()?.into_owned(),
                usize::try_from(entry.header_start())?,
                entry.compressed_size(),
                entry.size(),
            )
        };
        let header = bytes
            .get(header_start..header_start + 30)
            .ok_or("data-descriptor local header")?;
        let flags = u16::from_le_bytes([header[6], header[7]]);
        let crc32 = u32::from_le_bytes([header[14], header[15], header[16], header[17]]);
        let compressed = u32::from_le_bytes([header[18], header[19], header[20], header[21]]);
        let uncompressed = u32::from_le_bytes([header[22], header[23], header[24], header[25]]);
        assert_ne!(0, flags & (1 << 3), "{name} must use a data descriptor");
        assert_eq!(
            (0, 0, 0),
            (crc32, compressed, uncompressed),
            "{name} local header must defer CRC and sizes"
        );
        if name == "word/document.xml" {
            document_sizes = Some((compressed_size, uncompressed_size));
        }
    }
    assert_eq!(Some((1383, 4907)), document_sizes);
    Ok(())
}

#[test]
fn zip64_data_descriptor_package_passes_bounded_preflight() -> TestResult {
    let bytes = streaming_package(&[("word/document.xml", b"<w:document/>")], true)?;
    let flags = u16::from_le_bytes([bytes[6], bytes[7]]);
    assert_ne!(0, flags & (1 << 3), "fixture must use a data descriptor");
    let version_needed = u16::from_le_bytes([bytes[4], bytes[5]]);
    assert!(
        version_needed >= 45,
        "fixture must require ZIP64 extraction"
    );
    let name_length = usize::from(u16::from_le_bytes([bytes[26], bytes[27]]));
    let extra_length = usize::from(u16::from_le_bytes([bytes[28], bytes[29]]));
    let extra_start = 30 + name_length;
    assert!(
        bytes[extra_start..extra_start + extra_length]
            .windows(2)
            .any(|window| window == [1, 0]),
        "fixture must contain a ZIP64 extra field"
    );

    let report = OfficePackagePreflight::inspect(&docx(bytes), OfficePreflightLimits::strict())?;
    assert_eq!(1, report.entry_count);
    Ok(())
}

#[test]
fn corrupt_local_entry_header_fails_during_archive_scan() -> TestResult {
    assert!(matches!(
        OfficePackagePreflight::inspect(
            &docx(corrupt_local_header_package()?),
            OfficePreflightLimits::strict(),
        ),
        Err(OfficePreflightError::InvalidArchive { .. })
    ));
    Ok(())
}

#[test]
fn corrupt_stored_entry_crc_fails_during_archive_scan() -> TestResult {
    assert!(matches!(
        OfficePackagePreflight::inspect(
            &docx(corrupt_stored_entry_data()?),
            OfficePreflightLimits::strict(),
        ),
        Err(OfficePreflightError::InvalidArchive { .. })
    ));
    Ok(())
}
