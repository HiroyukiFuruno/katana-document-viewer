use super::*;

const BACKGROUND_SURFACE_WIDTH: u32 = 200;

pub(super) fn svg() -> &'static str {
    r#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"><rect width="40" height="20" fill="red"/></svg>"#
}

pub(super) fn wide_svg() -> &'static str {
    r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="80"><rect width="200" height="80" fill="red"/></svg>"#
}

pub(super) fn odd_width_svg() -> &'static str {
    r#"<svg xmlns="http://www.w3.org/2000/svg" width="41" height="20"><path d="M1 19 L40 1" stroke="white" stroke-width="1"/></svg>"#
}

pub(super) fn antialias_edge_svg() -> &'static str {
    r#"<svg xmlns="http://www.w3.org/2000/svg" width="41" height="20"><path d="M1 19 L40 1" stroke="white" stroke-width="1.25" stroke-linecap="round"/></svg>"#
}

pub(super) fn transparent_base_svg() -> &'static str {
    r##"<svg xmlns="http://www.w3.org/2000/svg" width="2" height="1"><rect x="1" width="1" height="1" fill="#d4d4d4"/></svg>"##
}

pub(super) fn large_svg() -> &'static str {
    r#"<svg xmlns="http://www.w3.org/2000/svg" width="1600" height="1200"><rect width="1600" height="1200" fill="red"/></svg>"#
}

pub(super) fn oversized_svg() -> &'static str {
    r#"<svg xmlns="http://www.w3.org/2000/svg" width="5000" height="2500"><rect width="5000" height="2500" fill="red"/></svg>"#
}

pub(super) fn math_svg() -> &'static str {
    r#"<svg xmlns="http://www.w3.org/2000/svg" width="8.704ex" height="1.912ex"><text x="0" y="10">E = mc^2</text></svg>"#
}

pub(super) fn image_artifact(
    id: ArtifactId,
    format: ArtifactFormat,
    bytes: Vec<u8>,
) -> crate::Artifact {
    ArtifactFactory::image_asset_with_id(
        id,
        format,
        DocumentId("doc".to_string()),
        SourceRevision("rev".to_string()),
        ArtifactBytes { bytes },
        "test",
        ArtifactDiagnostics {
            entries: Vec::new(),
        },
    )
}

pub(super) fn assert_near(expected: f32, actual: f32) {
    assert!(
        (expected - actual).abs() <= 0.01,
        "expected {expected}, actual {actual}"
    );
}

pub(super) fn encode_png() -> Result<Vec<u8>, image::ImageError> {
    let mut bytes = Vec::new();
    PngEncoder::new(&mut bytes)
        .write_image(&RED_PIXEL_RGBA, 1, 1, image::ColorType::Rgba8.into())
        .map(|()| bytes)
}

pub(super) fn direct_fixture(extension: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/fixtures/direct")
        .join(format!("kdv-icon.{extension}"))
}

pub(super) fn background_surface(
    background: [u8; 4],
) -> Result<super::super::ViewerImageSurface, super::super::ViewerImageSurfaceError> {
    let artifact = image_artifact(
        ArtifactId("doc:diagram:transparent-base".to_string()),
        ArtifactFormat::Svg,
        transparent_base_svg().as_bytes().to_vec(),
    );
    ViewerImageSurfaceFactory::from_diagram_artifact_with_background(
        &artifact,
        BACKGROUND_SURFACE_WIDTH,
        background,
    )
}
