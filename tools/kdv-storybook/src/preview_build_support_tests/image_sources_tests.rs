use super::*;

#[test]
fn direct_image_fixture_source_uses_absolute_file_uri() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::temp_dir().join("kdv storybook direct image.png");
    std::fs::write(&path, b"image bytes")?;
    let source = PreviewBuildSupport::source_for_fixture(&crate::catalog::StorybookFixture {
        label: "direct/kdv-icon.png".to_string(),
        path: path.clone(),
    })?;
    let document_id = source
        .document_id
        .as_deref()
        .ok_or_else(|| std::io::Error::other("missing document id"))?;

    assert!(!document_id.starts_with("//?/"));
    assert_eq!(path.canonicalize()?, Path::new(document_id).canonicalize()?);
    assert_eq!(
        PreviewBuildSupport::file_uri_for_document_id(document_id),
        source.content
    );
    let _ = std::fs::remove_file(path);
    Ok(())
}

#[test]
fn relative_direct_image_fixture_source_uses_absolute_file_uri()
-> Result<(), Box<dyn std::error::Error>> {
    let relative_path =
        std::path::PathBuf::from("target/kdv-storybook-source-tests/kdv relative icon.png");
    if let Some(parent) = relative_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&relative_path, b"image bytes")?;
    let source = PreviewBuildSupport::source_for_fixture(&crate::catalog::StorybookFixture {
        label: "direct/kdv-icon.png".to_string(),
        path: relative_path.clone(),
    })?;
    let document_id = source
        .document_id
        .as_deref()
        .ok_or_else(|| std::io::Error::other("missing document id"))?;

    assert!(source.content.starts_with("file:///"));
    assert!(!document_id.starts_with("//?/"));
    assert_eq!(
        relative_path.canonicalize()?,
        Path::new(document_id).canonicalize()?
    );
    let _ = std::fs::remove_file(relative_path);
    Ok(())
}

#[test]
fn windows_direct_image_fixture_source_uses_valid_file_uri() {
    let document_id = "D:/a/katana-document-viewer/assets/fixtures/direct/kdv-icon.png";

    assert_eq!(
        "file:///D:/a/katana-document-viewer/assets/fixtures/direct/kdv-icon.png",
        PreviewBuildSupport::file_uri_for_document_id(document_id)
    );
}

#[test]
fn windows_extended_drive_path_becomes_a_regular_document_id() {
    let path = std::path::Path::new(r"\\?\D:\a\katana-document-viewer\index.html");

    assert_eq!(
        "D:/a/katana-document-viewer/index.html",
        PreviewBuildSupport::document_id_for_path(path)
    );
}
