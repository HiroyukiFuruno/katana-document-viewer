use super::{
    ArtifactFormat, ArtifactId, ViewerImageSurfaceError, ViewerImageSurfaceFactory, image_artifact,
};

#[test]
fn invalid_utf8_is_rejected_by_each_svg_entrypoint() {
    let artifact = image_artifact(
        ArtifactId("invalid-svg-encoding".to_string()),
        ArtifactFormat::Svg,
        vec![0xff],
    );
    for result in [
        ViewerImageSurfaceFactory::from_artifact(&artifact, 200),
        ViewerImageSurfaceFactory::from_diagram_artifact(&artifact, 200),
        ViewerImageSurfaceFactory::from_fullscreen_diagram_artifact(&artifact, 200),
        ViewerImageSurfaceFactory::from_export_surface_diagram_artifact(&artifact, 200),
    ] {
        assert_eq!(Err(ViewerImageSurfaceError::InvalidSvgEncoding), result);
    }
}
