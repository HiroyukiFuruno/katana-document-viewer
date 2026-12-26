use super::support::*;

#[test]
fn external_hyperlink_is_accepted_without_granting_resource_access() -> TestResult {
    let relationship = br#"<Relationships><Relationship Id="rIdLink" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink" Target="https://example.invalid/documentation" TargetMode="External"/></Relationships>"#;
    let bytes = package(&[
        ("ppt/presentation.xml", b"<p:presentation/>"),
        ("ppt/slides/_rels/slide1.xml.rels", relationship),
    ])?;
    let report = OfficePackagePreflight::inspect(
        &office(bytes, OfficeDocumentFormat::Pptx),
        OfficePreflightLimits::strict(),
    )?;
    assert_eq!(1, report.external_relationship_count);
    Ok(())
}

#[test]
fn external_fetchable_relationship_is_rejected_before_an_engine_can_open_it() -> TestResult {
    assert!(matches!(
        OfficePackagePreflight::inspect(
            &source("external-image.docx", OfficeDocumentFormat::Docx)?,
            OfficePreflightLimits::strict(),
        ),
        Err(error)
            if matches!(&error, OfficePreflightError::ExternalResourceBlocked { .. })
                && error.diagnostic().code == ViewerDiagnosticCode::ExternalResourceBlocked
    ));
    Ok(())
}

#[test]
fn active_content_is_accepted_for_quarantined_static_display() -> TestResult {
    let report = OfficePackagePreflight::inspect(
        &source("macro-marker.docx", OfficeDocumentFormat::Docx)?,
        OfficePreflightLimits::strict(),
    )?;

    assert!(report.entry_count > 0);
    Ok(())
}

#[test]
fn high_expansion_package_is_rejected_without_inflating_the_large_entry() -> TestResult {
    assert!(matches!(
        OfficePackagePreflight::inspect(
            &source("oversized-document.docx", OfficeDocumentFormat::Docx)?,
            OfficePreflightLimits::strict(),
        ),
        Err(error)
            if matches!(&error, OfficePreflightError::ResourceLimitExceeded { .. })
                && error.diagnostic().code == ViewerDiagnosticCode::ResourceLimitExceeded
    ));
    Ok(())
}

#[test]
fn declared_format_and_mime_must_match() -> TestResult {
    let mut package = source("representative.docx", OfficeDocumentFormat::Docx)?;
    package.mime = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet".to_owned();

    let expected = OfficePreflightError::UnsupportedMime {
        format: OfficeDocumentFormat::Docx,
        mime: package.mime.clone(),
    };
    let error = match OfficePackagePreflight::inspect(&package, OfficePreflightLimits::strict()) {
        Err(error) => error,
        Ok(_) => return Err("mismatched MIME did not fail".into()),
    };
    assert_eq!(expected, error);
    assert_eq!(
        ViewerDiagnosticCode::UnsupportedFormat,
        error.diagnostic().code
    );
    Ok(())
}
