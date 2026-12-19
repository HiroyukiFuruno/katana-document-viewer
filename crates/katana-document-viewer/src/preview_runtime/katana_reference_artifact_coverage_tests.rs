use super::reference_files::ReferenceArtifactFiles;
use super::reference_parity::{
    OpenSpecRequirementParity, ParityAuditCategory, ParityAuditRequirement, ReferenceParity,
    ReferenceRequirement, RuntimeParityRequirement,
};
use super::reference_payload::ReferenceArtifactPayload;
use std::path::Path;

#[test]
fn reference_files_only_collect_auditable_extensions() -> Result<(), Box<dyn std::error::Error>> {
    let root = tempfile::tempdir()?;
    let missing = ReferenceArtifactFiles::reference_artifact_files(root.path());
    assert!(
        matches!(missing, Err(e) if e.downcast_ref::<std::io::Error>()
        .is_some_and(|io| io.kind() == std::io::ErrorKind::NotFound))
    );
    let directory = root.path().join("assets/reference/katana/nested");
    std::fs::create_dir_all(&directory)?;
    for name in ["a.html", "b.pdf", "c.png", "ignored.txt"] {
        std::fs::write(directory.join(name), b"x")?;
    }
    let mut files = ReferenceArtifactFiles::reference_artifact_files(root.path())?;
    files.sort();
    assert_eq!(
        files,
        [
            "assets/reference/katana/nested/a.html",
            "assets/reference/katana/nested/b.pdf",
            "assets/reference/katana/nested/c.png",
        ]
    );
    Ok(())
}

#[test]
fn reference_recipes_require_headers_and_terminators() -> Result<(), String> {
    assert_eq!(
        ReferenceArtifactFiles::recipe_body("a:\none\n\nb:\r\none\r\n\r\n", "a")?,
        "a:\none"
    );
    assert_eq!(
        ReferenceArtifactFiles::recipe_body("a:\r\none\r\n\r\n", "a")?,
        "a:\r\none"
    );
    assert!(ReferenceArtifactFiles::recipe_body("a:\none", "missing").is_err());
    assert!(ReferenceArtifactFiles::recipe_body("a:\none", "a").is_err());
    Ok(())
}

#[test]
fn parity_requires_a_workspace_and_nonempty_requirement_names() {
    assert!(ReferenceParity::workspace_root_from(Path::new("single-level")).is_err());
    assert!(ReferenceParity::workspace_root().is_ok());
    assert_eq!(
        ReferenceParity::openspec_requirement_names(
            "x\n### Requirement: A\n### Requirement: \n### Requirement: B"
        )
        .collect::<Vec<_>>(),
        ["A", "B"]
    );
}

#[test]
fn parity_categories_recognize_primary_and_supporting_gates() {
    for (gate, category) in [
        ("visual", ParityAuditCategory::Visual),
        ("search", ParityAuditCategory::Semantic),
        ("window", ParityAuditCategory::Interaction),
        ("performance", ParityAuditCategory::Performance),
    ] {
        assert!(ReferenceParity::gate_matches_category(gate, category));
    }
    assert!(!ReferenceParity::gate_matches_category(
        "none",
        ParityAuditCategory::Visual
    ));
    let open = OpenSpecRequirementParity::new("r", &["g"]);
    assert_eq!(open.requirement, "r");
    assert_eq!(open.gates, &["g"]);
    let runtime =
        RuntimeParityRequirement::new("r", "none", &["search"], &[ParityAuditCategory::Semantic]);
    assert!(runtime.has_gate_for_category(ParityAuditCategory::Semantic));
    let audit = ParityAuditRequirement::new("r", "x", &["visual"], &[ParityAuditCategory::Visual]);
    assert!(audit.has_gate_for_category(ParityAuditCategory::Visual));
}

#[test]
fn reference_requirement_checks_files_and_failures() -> Result<(), Box<dyn std::error::Error>> {
    let root = tempfile::tempdir()?;
    let directory = root.path().join("refs");
    std::fs::create_dir_all(&directory)?;
    let requirement = ReferenceRequirement::new("refs", "png");
    assert!(!requirement.has_reference_artifact(&directory)?);
    std::fs::write(directory.join("a.png"), b"x")?;
    std::fs::write(directory.join(".gitkeep"), b"")?;
    assert!(requirement.is_reference_artifact(&directory.join("a.png")));
    assert!(!requirement.is_reference_artifact(&directory.join(".gitkeep")));
    assert!(!requirement.is_reference_artifact(&directory.join("a.txt")));
    assert!(requirement.has_reference_artifact(&directory)?);
    requirement.assert_satisfied(root.path())?;
    Ok(())
}

#[test]
fn reference_requirements_reject_missing_or_empty_directories() -> std::io::Result<()> {
    let empty = tempfile::tempdir()?;
    assert!(
        std::panic::catch_unwind(
            || ReferenceRequirement::new("missing", "png").assert_satisfied(empty.path())
        )
        .is_err()
    );
    std::fs::create_dir_all(empty.path().join("refs"))?;
    assert!(
        std::panic::catch_unwind(
            || ReferenceRequirement::new("refs", "png").assert_satisfied(empty.path())
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn reference_payload_checks_valid_and_invalid_inputs() -> Result<(), Box<dyn std::error::Error>> {
    let root = tempfile::tempdir()?;
    assert_eq!(ReferenceArtifactPayload::new("a.html").minimum_size(), 512);
    assert_eq!(ReferenceArtifactPayload::new("b.pdf").minimum_size(), 1024);
    assert_eq!(ReferenceArtifactPayload::new("c.png").minimum_size(), 1024);
    assert_eq!(ReferenceArtifactPayload::new("x.bin").minimum_size(), 1);
    let mut html = b"<!doctype html> data-kdv-export-style".to_vec();
    html.resize(512, b'x');
    let mut pdf = b"%PDF-1.7".to_vec();
    pdf.resize(1024, b'x');
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    png.resize(1024, b'x');
    std::fs::write(root.path().join("a.html"), html)?;
    std::fs::write(root.path().join("b.pdf"), pdf)?;
    std::fs::write(root.path().join("c.png"), png)?;
    for name in ["a.html", "b.pdf", "c.png"] {
        ReferenceArtifactPayload::new(name).assert_valid(root.path())?;
    }
    Ok(())
}

#[test]
fn unsupported_or_absent_extensions_and_non_utf8_html_fail_validation() -> std::io::Result<()> {
    let root = tempfile::tempdir()?;
    for (name, cause) in [
        ("x.bin", "unsupported"),
        ("x", "no extension"),
        ("x.html", "not UTF-8"),
    ] {
        std::fs::write(root.path().join(name), [0xff; 512])?;
        let result = ReferenceArtifactPayload::new(name).assert_valid(root.path());
        assert!(matches!(result, Err(e) if e.to_string().contains(cause)));
    }
    Ok(())
}

#[test]
fn size_and_signature_checks_reject_corrupt_references() -> std::io::Result<()> {
    let root = tempfile::tempdir()?;
    for (name, size) in [
        ("small.png", 3),
        ("bad.pdf", 1024),
        ("bad.png", 1024),
        ("bad.html", 512),
    ] {
        std::fs::write(root.path().join(name), vec![b'x'; size])?;
        let payload = ReferenceArtifactPayload::new(name);
        assert!(std::panic::catch_unwind(|| payload.assert_valid(root.path())).is_err());
    }
    Ok(())
}
