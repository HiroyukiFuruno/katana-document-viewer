use super::super::KucNodeFactory;
use super::super::media_fixture::*;
use super::super::media_frame_tests_support::find_image_surface;
use crate::test_assert::KucTestExpect;
use katana_document_viewer::{ArtifactId, ViewerInteractionConfig};
use katana_ui_core::render_model::{UiDimension, UiNodeKind};

#[test]
fn diagram_controls_keep_katana_min_container_height_for_short_surface() {
    let factory =
        KucNodeFactory::new(&[], STORYBOOK_MEDIA_MAX_WIDTH).interaction(ViewerInteractionConfig {
            hover_highlight_enabled: true,
            selection_enabled: true,
            image_controls_enabled: false,
            diagram_controls_enabled: true,
            code_controls_enabled: true,
        });
    let node = diagram_node();
    let media =
        factory.image_surface_node(&node, &ArtifactId("artifact".to_string()), image_surface());

    let framed = factory.media_with_controls(&node, media);

    assert_eq!(
        UiDimension::Px(KATANA_MIN_CONTROL_CONTAINER_HEIGHT_PX),
        framed.props().common.height
    );
}

#[test]
fn diagram_controls_pass_katana_container_height_to_image_surface() {
    let factory =
        KucNodeFactory::new(&[], STORYBOOK_MEDIA_MAX_WIDTH).interaction(ViewerInteractionConfig {
            hover_highlight_enabled: true,
            selection_enabled: true,
            image_controls_enabled: false,
            diagram_controls_enabled: true,
            code_controls_enabled: true,
        });
    let node = diagram_node();
    let media =
        factory.image_surface_node(&node, &ArtifactId("artifact".to_string()), image_surface());

    let framed = factory.media_with_controls(&node, media);
    let image = find_image_surface(&framed);
    assert!(image.is_some(), "diagram image surface");
    let Some(image) = image else {
        return;
    };

    assert_eq!(
        UiDimension::Px(KATANA_MIN_CONTROL_CONTAINER_HEIGHT_PX),
        image.props().common.height,
        "controls-on diagrams must render the image inside the same KatanA container rect as controls-off diagrams"
    );
}

#[test]
fn fullscreen_diagram_controls_pass_viewport_height_to_centered_image_surface() {
    let mut viewports = viewport_states();
    viewports
        .get_mut("diagram")
        .kuc_expect("diagram viewport fixture")
        .fullscreen_open = true;
    let factory = KucNodeFactory::new(&[], STORYBOOK_MEDIA_MAX_WIDTH)
        .interaction(ViewerInteractionConfig {
            hover_highlight_enabled: true,
            selection_enabled: true,
            image_controls_enabled: false,
            diagram_controls_enabled: true,
            code_controls_enabled: true,
        })
        .diagram_viewports(&viewports)
        .fullscreen_viewport_size(640, 600);
    let node = diagram_node();
    let media =
        factory.image_surface_node(&node, &ArtifactId("artifact".to_string()), image_surface());

    let framed = factory.media_with_controls(&node, media);
    let image = find_image_surface(&framed);
    assert!(image.is_some(), "fullscreen diagram image surface");
    let Some(image) = image else {
        return;
    };

    assert_eq!(
        UiDimension::Px(640),
        framed.props().common.width,
        "fullscreen media frame must use the full viewer width so controls and backdrop share the same KatanA fullscreen rect"
    );
    assert_eq!(
        UiDimension::Px(600),
        framed.props().common.height,
        "fullscreen media frame must use the viewport height so controls and body share one KatanA fullscreen rect"
    );
    assert_eq!(
        UiDimension::Px(600),
        image.props().common.height,
        "fullscreen diagram image must be centered inside the same viewport-height media frame"
    );
}

#[test]
fn diagram_frame_keeps_katana_min_container_height_when_controls_are_hidden() {
    let factory =
        KucNodeFactory::new(&[], STORYBOOK_MEDIA_MAX_WIDTH).interaction(ViewerInteractionConfig {
            hover_highlight_enabled: true,
            selection_enabled: true,
            image_controls_enabled: false,
            diagram_controls_enabled: false,
            code_controls_enabled: true,
        });
    let node = diagram_node();
    let media =
        factory.image_surface_node(&node, &ArtifactId("artifact".to_string()), image_surface());

    let framed = factory.media_with_controls(&node, media);

    assert_eq!(UiNodeKind::ImageSurface, framed.kind());
    assert_eq!(
        UiDimension::Px(KATANA_MIN_CONTROL_CONTAINER_HEIGHT_PX),
        framed.props().common.height
    );
}
