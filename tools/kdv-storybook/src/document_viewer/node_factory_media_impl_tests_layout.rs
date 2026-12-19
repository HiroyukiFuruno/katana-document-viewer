use super::super::KucNodeFactory;
use super::super::media_fixture::*;
use super::super::media_frame_tests_support::find_image_surface;
use crate::test_assert::KucTestExpect;
use katana_document_viewer::{ArtifactId, ViewerImageSurface, ViewerNodeKind, ViewerRect};
use katana_ui_core::render_model::{UiDimension, UiNodeKind, UiVisualRole};

#[test]
fn image_surface_node_uses_default_transform_without_viewport_state() {
    let node = viewer_node(ViewerNodeKind::Image, "image", "image");
    let factory = KucNodeFactory::new(&[], STORYBOOK_MEDIA_MAX_WIDTH);

    let ui_node = factory.image_surface_node(
        &node,
        &ArtifactId("artifact".to_string()),
        ViewerImageSurface {
            fingerprint: "fingerprint".to_string(),
            width: IMAGE_SURFACE_WIDTH,
            height: IMAGE_SURFACE_HEIGHT,
            display_width: (IMAGE_SURFACE_WIDTH * 100 / IMAGE_SURFACE_CONTENT_SCALE) as f32,
            display_height: (IMAGE_SURFACE_HEIGHT * 100 / IMAGE_SURFACE_CONTENT_SCALE) as f32,
            content_scale: IMAGE_SURFACE_CONTENT_SCALE,
            rgba: opaque_rgba_surface(),
        },
    );

    assert_eq!(UiNodeKind::ImageSurface, ui_node.kind());
    assert_eq!(UiVisualRole::MediaFrame, ui_node.props().visual_role);
    assert!(!has_style_class(&ui_node, "kdv-document-media"));
    assert_eq!(
        IMAGE_SURFACE_CONTENT_SCALE,
        ui_node.props().image_surface.transform.zoom_percent
    );
    assert_eq!(0, ui_node.props().image_surface.transform.pan_x);
    assert_eq!(0, ui_node.props().image_surface.transform.pan_y);
}

#[test]
fn media_max_width_uses_katana_viewer_row_width_for_interactive_diagram() {
    let factory = KucNodeFactory::new(&[], KATANA_VIEWER_ROW_MAX_WIDTH);

    assert_eq!(
        KATANA_VIEWER_ROW_MAX_WIDTH,
        factory.media_max_width(&viewer_node(ViewerNodeKind::Image, "image", "image"))
    );
    assert_eq!(
        KATANA_VIEWER_ROW_MAX_WIDTH,
        factory.media_max_width(&diagram_node())
    );
    assert_eq!(
        MATH_MEDIA_MAX_WIDTH,
        factory.media_max_width(&viewer_node(ViewerNodeKind::Math, "math", "math"))
    );
}

#[test]
fn interactive_diagram_keeps_intrinsic_body_width_while_row_stays_full_width() {
    let mut node = diagram_node();
    node.rect = ViewerRect {
        x: 0.0,
        y: 0.0,
        width: KATANA_VIEWER_ROW_MAX_WIDTH as f32,
        height: 507.0,
    };
    let factory = KucNodeFactory::new(&[], KATANA_VIEWER_ROW_MAX_WIDTH);
    let surface = ViewerImageSurface {
        fingerprint: "wide-diagram".to_string(),
        width: 2400,
        height: 1200,
        display_width: 1200.0,
        display_height: 600.0,
        content_scale: 200,
        rgba: [0, 0, 0, OPAQUE_ALPHA].repeat(2400 * 1200),
    };

    let media = factory.image_surface_node(&node, &ArtifactId("artifact".to_string()), surface);
    let row = factory.node_with_viewer_height(media, &node);
    let image = find_image_surface(&row).kuc_expect("diagram image surface");

    assert_eq!(
        UiDimension::Px(KATANA_VIEWER_ROW_MAX_WIDTH as u16),
        row.props().common.width
    );
    assert_eq!(
        UiDimension::Auto,
        image.props().common.width,
        "diagram image body must keep its exact intrinsic display size; the full row width belongs to the wrapper"
    );
    assert_eq!(
        1_200_000,
        image.props().image_surface.display_width_milli,
        "diagram body keeps SVG intrinsic display size and the renderer downscales to the row width when needed"
    );
    assert_eq!(600_000, image.props().image_surface.display_height_milli);
}

#[test]
fn media_max_width_keeps_export_surface_diagram_contract() {
    let factory = KucNodeFactory::new(&[], EXPORT_MEDIA_MAX_WIDTH).export_surface(true);

    assert_eq!(
        DIAGRAM_MEDIA_MAX_WIDTH,
        factory.media_max_width(&diagram_node())
    );
}
