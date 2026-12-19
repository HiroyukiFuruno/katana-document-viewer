use katana_document_viewer::{ViewerImageSurface, ViewerNode};
use katana_ui_core::atom::ImageSurface;
use katana_ui_core::layout::{Alignment, Row};
use katana_ui_core::render_model::{UiDimension, UiNode};

pub(super) fn html_badge_surface_node(
    node: &ViewerNode,
    surface: ViewerImageSurface,
    surface_height: u32,
) -> Option<UiNode> {
    let image = badge_image_surface(surface)?.accessibility_label(node.text.clone());
    Some(
        UiNode::from(Row::new().align(Alignment::Center).child(image))
            .height(UiDimension::Px(surface_height as u16)),
    )
}

pub(super) fn badge_image_surface(surface: ViewerImageSurface) -> Option<ImageSurface> {
    let image = ImageSurface::from_rgba(
        "html badge row",
        surface.fingerprint,
        surface.width,
        surface.height,
        surface.rgba,
    )
    .ok()?;
    // WHY: テクスチャの上限で縮小しても、元SVGの表示寸法は変わらない。
    Some(
        image
            .content_scale(surface.content_scale)
            .display_size_exact(surface.display_width, surface.display_height),
    )
}
