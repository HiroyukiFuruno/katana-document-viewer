use super::super::KucNodeFactory;
use super::super::media_fixture::*;
use super::super::media_frame_tests_support::find_image_surface;
use crate::test_assert::KucTestExpect;
use katana_document_viewer::{ArtifactId, ViewerImageSurface, ViewerInteractionConfig, ViewerRect};
use katana_ui_core::render_model::{UiDimension, UiVisualRole};

#[test]
fn viewer_row_height_does_not_expand_diagram_image_container() {
    let factory =
        KucNodeFactory::new(&[], DIAGRAM_MEDIA_MAX_WIDTH).interaction(ViewerInteractionConfig {
            hover_highlight_enabled: false,
            selection_enabled: false,
            image_controls_enabled: false,
            diagram_controls_enabled: false,
            code_controls_enabled: false,
        });
    let mut node = diagram_node();
    node.rect = ViewerRect {
        x: 0.0,
        y: 0.0,
        width: 860.0,
        height: 487.0,
    };
    let surface = ViewerImageSurface {
        fingerprint: "katana-flowchart".to_string(),
        width: 640,
        height: 890,
        display_width: 320.0,
        display_height: 445.0,
        content_scale: 200,
        rgba: [0, 0, 0, OPAQUE_ALPHA].repeat(640 * 890),
    };

    let media = factory.image_surface_node(&node, &ArtifactId("artifact".to_string()), surface);
    let media = factory.media_with_controls(&node, media);
    let row = factory.node_with_viewer_height(media, &node);
    let image = find_image_surface(&row).kuc_expect("diagram image surface");

    assert_eq!(
        UiDimension::Px(487),
        row.props().common.height,
        "viewer row keeps KDV layout height for scroll/anchor spacing"
    );
    assert_eq!(
        UiDimension::Px(445),
        image.props().common.height,
        "image container must stay at the KatanA media height and not include trailing viewer row gap"
    );
}

#[test]
fn viewer_row_height_expands_to_unclipped_diagram_media_frame() {
    let factory =
        KucNodeFactory::new(&[], DIAGRAM_MEDIA_MAX_WIDTH).interaction(ViewerInteractionConfig {
            hover_highlight_enabled: false,
            selection_enabled: false,
            image_controls_enabled: false,
            diagram_controls_enabled: false,
            code_controls_enabled: false,
        });
    let mut node = diagram_node();
    node.rect = ViewerRect {
        x: 0.0,
        y: 0.0,
        width: 860.0,
        height: 412.0,
    };
    let surface = ViewerImageSurface {
        fingerprint: "katana-flowchart-native".to_string(),
        width: 640,
        height: 890,
        display_width: 320.0,
        display_height: 445.0,
        content_scale: 200,
        rgba: [0, 0, 0, OPAQUE_ALPHA].repeat(640 * 890),
    };

    let media = factory.image_surface_node(&node, &ArtifactId("artifact".to_string()), surface);
    let media = factory.media_with_controls(&node, media);
    let row = factory.node_with_viewer_height(media, &node);

    assert_eq!(
        UiDimension::Px(445),
        row.props().common.height,
        "a native-size diagram media frame must not overlap the following viewer row"
    );
}

#[test]
fn diagram_media_row_wrapper_uses_full_katana_row_width_even_without_extra_height() {
    let factory = KucNodeFactory::new(&[], KATANA_VIEWER_ROW_MAX_WIDTH).interaction(
        ViewerInteractionConfig {
            hover_highlight_enabled: false,
            selection_enabled: false,
            image_controls_enabled: false,
            diagram_controls_enabled: false,
            code_controls_enabled: false,
        },
    );
    let mut node = diagram_node();
    node.rect = ViewerRect {
        x: 0.0,
        y: 0.0,
        width: KATANA_VIEWER_ROW_MAX_WIDTH as f32,
        height: 267.0,
    };
    let surface = ViewerImageSurface {
        fingerprint: "katana-state".to_string(),
        width: 1162,
        height: 574,
        display_width: 538.0,
        display_height: 267.0,
        content_scale: 200,
        rgba: [0, 0, 0, OPAQUE_ALPHA].repeat(1162 * 574),
    };

    let media = factory.image_surface_node(&node, &ArtifactId("artifact".to_string()), surface);
    let media = factory.media_with_controls(&node, media);
    let row = factory.node_with_viewer_height(media, &node);
    let image = find_image_surface(&row).kuc_expect("diagram image surface");

    assert_eq!(
        UiDimension::Px(KATANA_VIEWER_ROW_MAX_WIDTH as u16),
        row.props().common.width,
        "KatanA diagram rows allocate the full available width even when the image height exactly matches the row height"
    );
    assert_eq!(
        UiVisualRole::MediaFrame,
        row.props().visual_role,
        "the full-width row owns the media frame background"
    );
    assert_eq!(
        UiDimension::Auto,
        image.props().common.width,
        "the full-width row must not upscale the image body"
    );
}
