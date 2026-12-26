use super::support::*;

#[test]
fn every_resource_budget_is_enforced_through_the_public_preflight() -> TestResult {
    let main = b"<w:document>bounded content</w:document>";
    let relationship = b"<Relationships/>";
    let bytes = package(&[
        ("word/document.xml", main.as_slice()),
        ("word/_rels/document.xml.rels", relationship.as_slice()),
    ])?;

    let cases = [
        (
            OfficeResourceLimitKind::SourceBytes,
            OfficePreflightLimits {
                max_source_bytes: bytes.len() as u64 - 1,
                ..OfficePreflightLimits::strict()
            },
        ),
        (
            OfficeResourceLimitKind::EntryCount,
            OfficePreflightLimits {
                max_entries: 1,
                ..OfficePreflightLimits::strict()
            },
        ),
        (
            OfficeResourceLimitKind::EntryBytes,
            OfficePreflightLimits {
                max_entry_uncompressed_bytes: main.len() as u64 - 1,
                ..OfficePreflightLimits::strict()
            },
        ),
        (
            OfficeResourceLimitKind::TotalUncompressedBytes,
            OfficePreflightLimits {
                max_total_uncompressed_bytes: main.len() as u64,
                ..OfficePreflightLimits::strict()
            },
        ),
        (
            OfficeResourceLimitKind::CompressionRatio,
            OfficePreflightLimits {
                max_compression_ratio: 0,
                ..OfficePreflightLimits::strict()
            },
        ),
        (
            OfficeResourceLimitKind::RelationshipBytes,
            OfficePreflightLimits {
                max_relationship_bytes: relationship.len() as u64 - 1,
                ..OfficePreflightLimits::strict()
            },
        ),
    ];

    for (kind, limits) in cases {
        assert!(matches!(
            OfficePackagePreflight::inspect(&docx(bytes.clone()), limits),
            Err(OfficePreflightError::ResourceLimitExceeded {
                kind: actual,
                ..
            }) if actual == kind
        ));
    }
    Ok(())
}

#[test]
fn malformed_package_structures_fail_closed_through_the_public_preflight() -> TestResult {
    let main = b"<w:document/>";
    let cases = [
        package(&[("../escape.xml", b"unsafe"), ("word/document.xml", main)])?,
        duplicate_filename_package()?,
        package(&[("word/styles.xml", b"<w:styles/>")])?,
        package(&[
            ("word/document.xml", main),
            ("word/_rels/document.xml.rels", b"<"),
        ])?,
        package(&[
            ("word/document.xml", main),
            (
                "word/_rels/document.xml.rels",
                b"<Relationships><Relationship Target='a' Target='b'/></Relationships>",
            ),
        ])?,
        package(&[
            ("word/document.xml", main),
            (
                "word/_rels/document.xml.rels",
                b"<Relationships><Relationship Target='&bogus;'/></Relationships>",
            ),
        ])?,
    ];

    for (index, bytes) in cases.into_iter().enumerate() {
        let result = OfficePackagePreflight::inspect(&docx(bytes), OfficePreflightLimits::strict());
        assert!(
            matches!(
                &result,
                Err(error) if error.diagnostic().code == ViewerDiagnosticCode::InvalidDocument
            ),
            "malformed package case {index} returned {result:?}"
        );
    }
    Ok(())
}

#[test]
fn invalid_zip_bytes_and_default_limits_keep_typed_diagnostics() {
    let error = OfficePackagePreflight::inspect(
        &docx(b"not a zip".to_vec()),
        OfficePreflightLimits::default(),
    );
    assert!(matches!(
        error,
        Err(error) if error.diagnostic().code == ViewerDiagnosticCode::InvalidDocument
    ));
}

#[test]
fn nested_office_packages_are_bounded_recursively() -> TestResult {
    let leaf = package(&[("word/document.xml", b"<w:document/>")])?;
    let level_three = package(&[
        ("word/document.xml", b"<w:document/>"),
        ("word/embeddings/leaf.docx", leaf.as_slice()),
    ])?;
    let level_two = package(&[
        ("word/document.xml", b"<w:document/>"),
        ("word/embeddings/level-three.docx", level_three.as_slice()),
    ])?;
    let level_one = package(&[
        ("word/document.xml", b"<w:document/>"),
        ("word/embeddings/level-two.docx", level_two.as_slice()),
    ])?;
    let outer = package(&[
        ("word/document.xml", b"<w:document/>"),
        ("word/embeddings/level-one.docx", level_one.as_slice()),
    ])?;

    assert!(matches!(
        OfficePackagePreflight::inspect(&docx(outer), OfficePreflightLimits::strict()),
        Err(OfficePreflightError::ResourceLimitExceeded {
            kind: OfficeResourceLimitKind::EntryCount,
            ..
        })
    ));
    Ok(())
}

#[test]
fn nested_preflight_trace_counts_root_inspection_only() -> TestResult {
    let output = std::process::Command::new(std::env::current_exe()?)
        .args([
            "--exact",
            "nested_cases::nested_office_packages_are_bounded_recursively",
            "--nocapture",
        ])
        .env("DEBUG", "true")
        .output()?;
    assert!(output.status.success());
    let traces = String::from_utf8(output.stderr)?;
    assert_eq!(
        traces
            .lines()
            .filter(|line| { line.starts_with("[KDV_TRACE] stage=office.package_inspection ") })
            .count(),
        1,
        "nested inspections must not add inclusive root timings: {traces}"
    );
    assert!(!traces.contains("[KDV_TRACE] stage=office.preflight "));
    Ok(())
}
