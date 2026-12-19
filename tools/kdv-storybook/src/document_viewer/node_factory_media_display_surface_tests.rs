use super::super::media_fixture::*;
use super::KucNodeFactory;
use katana_document_viewer::{ArtifactId, ViewerNodeKind};
use katana_ui_core::render_model::{UiNode, UiNodeKind};

#[test]
fn image_surface_keeps_original_display_size() {
    let node = viewer_node(ViewerNodeKind::Image, "image", "image");
    let factory = KucNodeFactory::new(&[], STORYBOOK_MEDIA_MAX_WIDTH);
    let ui_node =
        factory.image_surface_node(&node, &ArtifactId("artifact".to_string()), image_surface());
    assert_eq!(2_000, ui_node.props().image_surface.display_width_milli);
    assert_eq!(1_000, ui_node.props().image_surface.display_height_milli);
}

pub(super) fn find_image_surface(node: &UiNode) -> Option<&UiNode> {
    if node.kind() == UiNodeKind::ImageSurface {
        return Some(node);
    }
    node.children().iter().find_map(find_image_surface)
}
