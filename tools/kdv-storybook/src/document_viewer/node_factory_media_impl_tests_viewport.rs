use super::super::KucNodeFactory;
use super::super::media_fixture::*;
use crate::test_assert::KucTestExpect;
use katana_document_viewer::{
    ArtifactBytes, ArtifactDiagnostics, ArtifactFactory, ArtifactFormat, ArtifactId, DocumentId,
    SourceRevision, ViewerImageSurface,
};
use katana_ui_core::render_model::{UiNode, UiNodeKind, UiVisualRole};

#[test]
fn export_surface_diagram_media_node_uses_export_raster_surface()
-> Result<(), Box<dyn std::error::Error>> {
    let artifact_id = ArtifactId("doc:diagram:wide".to_string());
    let artifact = ArtifactFactory::image_asset_with_id(
        artifact_id.clone(),
        ArtifactFormat::Svg,
        DocumentId("document".to_string()),
        SourceRevision("rev".to_string()),
        ArtifactBytes {
            bytes: br#"<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="600"><rect width="1200" height="600"/></svg>"#.to_vec(),
        },
        "test",
        ArtifactDiagnostics {
            entries: Vec::new(),
        },
    );
    let mut node = diagram_node();
    node.artifact_id = Some(artifact_id);
    let artifacts = [artifact];
    let factory = KucNodeFactory::new(&artifacts, EXPORT_MEDIA_MAX_WIDTH).export_surface(true);

    let ui_node = factory.media_node(&node);
    let image = find_image_surface(&ui_node).kuc_expect("export diagram image surface");

    assert_eq!(UiNodeKind::Stack, ui_node.kind());
    assert_eq!(UiVisualRole::ExportMediaFrame, ui_node.props().visual_role);
    assert_eq!(DIAGRAM_MEDIA_MAX_WIDTH, image.props().image_surface.width);
    assert_eq!(430, image.props().image_surface.height);
    assert_eq!(100, image.props().image_surface.content_scale);
    assert_eq!(
        DIAGRAM_MEDIA_MAX_WIDTH * 1000,
        image.props().image_surface.display_width_milli
    );
    assert_eq!(430_000, image.props().image_surface.display_height_milli);
    Ok(())
}

#[test]
fn diagram_surface_transform_uses_diagram_viewport_when_available() {
    let viewports = viewport_states();
    let factory = KucNodeFactory::new(&[], STORYBOOK_MEDIA_MAX_WIDTH).diagram_viewports(&viewports);
    let node = diagram_node();
    let ui_node =
        factory.image_surface_node(&node, &ArtifactId("artifact".to_string()), image_surface());
    assert_eq!(UiNodeKind::ImageSurface, ui_node.kind());
    assert_eq!(
        expected_transform(),
        ui_node.props().image_surface.transform
    );
}

#[test]
fn fullscreen_diagram_keeps_katana_original_size_without_upscaling() {
    let mut viewports = viewport_states();
    viewports
        .get_mut("diagram")
        .kuc_expect("diagram viewport fixture")
        .fullscreen_open = true;
    let node = diagram_node();
    let factory = KucNodeFactory::new(&[], KATANA_VIEWER_ROW_MAX_WIDTH)
        .diagram_viewports(&viewports)
        .fullscreen_viewport_height(600);
    let surface = ViewerImageSurface {
        fingerprint: "fullscreen-diagram".to_string(),
        width: KATANA_VIEWER_ROW_MAX_WIDTH * 2,
        height: KATANA_VIEWER_ROW_MAX_WIDTH,
        display_width: 320.0,
        display_height: 160.0,
        content_scale: 200,
        rgba: [0, 0, 0, OPAQUE_ALPHA]
            .repeat((KATANA_VIEWER_ROW_MAX_WIDTH * 2 * KATANA_VIEWER_ROW_MAX_WIDTH) as usize),
    };

    let ui_node = factory.image_surface_node(&node, &ArtifactId("artifact".to_string()), surface);

    assert_eq!(
        320_000,
        ui_node.props().image_surface.display_width_milli,
        "fullscreen diagram must use KatanA's min(width-fit, height-fit, 1.0) scale"
    );
    assert_eq!(160_000, ui_node.props().image_surface.display_height_milli);
}

#[test]
fn fullscreen_diagram_fits_height_inside_katana_padded_viewport() {
    let mut viewports = viewport_states();
    viewports
        .get_mut("diagram")
        .kuc_expect("diagram viewport fixture")
        .fullscreen_open = true;
    let node = diagram_node();
    let factory = KucNodeFactory::new(&[], KATANA_VIEWER_ROW_MAX_WIDTH)
        .diagram_viewports(&viewports)
        .fullscreen_viewport_height(600);
    let surface = ViewerImageSurface {
        fingerprint: "fullscreen-tall-diagram".to_string(),
        width: 1000,
        height: 1000,
        display_width: 1000.0,
        display_height: 1000.0,
        content_scale: 100,
        rgba: [0, 0, 0, OPAQUE_ALPHA].repeat(1_000_000),
    };

    let ui_node = factory.image_surface_node(&node, &ArtifactId("artifact".to_string()), surface);

    assert_eq!(
        520_000,
        ui_node.props().image_surface.display_width_milli,
        "fullscreen diagram must subtract KatanA's 40px top/bottom padding before fitting height"
    );
    assert_eq!(520_000, ui_node.props().image_surface.display_height_milli);
}

fn find_image_surface(node: &UiNode) -> Option<&UiNode> {
    if node.kind() == UiNodeKind::ImageSurface {
        return Some(node);
    }
    node.children().iter().find_map(find_image_surface)
}
