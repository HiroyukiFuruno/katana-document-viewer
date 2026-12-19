use super::super::node_factory_tests_support::viewer_node;
use super::KucNodeFactory;
use crate::preview_theme_bridge::KucThemeBridge;
use katana_document_viewer::{ViewerInteractionConfig, ViewerNodeKind, ViewerTypographyConfig};
use katana_ui_core::render_model::{UiDimension, UiNode, UiNodeKind, UiVisualRole};
use katana_ui_core::theme::ThemeSnapshot;
use katana_ui_core_storybook::UiTreeRenderArea;

#[test]
fn hover_surface_preserves_natural_host_geometry_and_semantic_id()
-> Result<(), Box<dyn std::error::Error>> {
    for kind in [
        ViewerNodeKind::Paragraph,
        ViewerNodeKind::Heading { level: 3 },
    ] {
        assert_hover_origin(kind)?;
    }
    Ok(())
}
fn assert_hover_origin(kind: ViewerNodeKind) -> Result<(), Box<dyn std::error::Error>> {
    let mut node = viewer_node(kind, "Body");
    node.rect.x = 12.0;
    node.rect.width = 184.0;
    node.rect.height = 36.0;
    let interaction = ViewerInteractionConfig {
        hover_highlight_enabled: true,
        selection_enabled: false,
        image_controls_enabled: false,
        diagram_controls_enabled: false,
        code_controls_enabled: false,
    };
    let normal_node = KucNodeFactory::new(&[], 240)
        .interaction(interaction.clone())
        .viewer_node(&node);
    let hovered_node = KucNodeFactory::new(&[], 240)
        .interaction(interaction)
        .hovered_node_id(Some(node.node_id.0.as_str()));

    let hovered_node = hovered_node.viewer_node(&node);

    assert_eq!(UiVisualRole::HoverSurface, hovered_node.props().visual_role);
    assert_eq!(
        UiDimension::Px(240),
        hovered_node.props().common.width,
        "hover/click surface must use the full Markdown row width, not the intrinsic text rect"
    );
    assert_eq!(node.node_id.0, hovered_node.props().common.semantic_node_id);
    assert_eq!(node.node_id.0, hovered_node.children()[0].id().as_str());

    let host =
        KucThemeBridge::document_host(ThemeSnapshot::light(), ViewerTypographyConfig::default());
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 240,
        height: 36,
        scroll_y: 0.0,
    };
    let normal_hit = host
        .document_node_hits(&normal_node, area)
        .into_iter()
        .find(|hit| hit.node_id.as_str() == node.node_id.0)
        .ok_or("normal text must expose its semantic node hit")?;
    let hovered_hit = host
        .document_node_hits(&hovered_node, area)
        .into_iter()
        .find(|hit| hit.node_id.as_str() == node.node_id.0)
        .ok_or("hovered text must retain its semantic node hit")?;

    assert_eq!(
        normal_hit.rect, hovered_hit.rect,
        "hover must retain normal natural Text geometry"
    );
    assert_eq!(228, hovered_hit.rect.width);
    let mut normal_canvas = crate::canvas::Canvas::new(240, 36, 0xffffff);
    let mut hovered_canvas = crate::canvas::Canvas::new(240, 36, 0xffffff);
    host.render(&mut normal_canvas, &normal_node, area);
    host.render(&mut hovered_canvas, &hovered_node, area);
    let ink_mask = |pixel: &u32| {
        let red = (pixel >> 16) & 255;
        let green = (pixel >> 8) & 255;
        let blue = pixel & 255;
        red < 100 && green < 100 && blue < 100
    };
    let normal_ink: Vec<_> = normal_canvas.pixels().iter().map(ink_mask).collect();
    let hovered_ink: Vec<_> = hovered_canvas.pixels().iter().map(ink_mask).collect();
    assert!(normal_ink.iter().filter(|pixel| **pixel).count() > 20);
    let missing_ink = normal_ink
        .iter()
        .zip(&hovered_ink)
        .filter(|(normal, hovered)| **normal && !**hovered)
        .count();
    assert_eq!(
        missing_ink,
        0,
        "hover must retain the original text pixels; normal={} hovered={}",
        normal_ink.iter().filter(|pixel| **pixel).count(),
        hovered_ink.iter().filter(|pixel| **pixel).count()
    );
    let missing_if_shifted = normal_ink
        .iter()
        .enumerate()
        .filter(|(index, normal)| **normal && (index % 240 < 12 || !hovered_ink[index - 12]))
        .count();
    assert!(missing_if_shifted > 20, "test must detect a 12px shift");
    let following = UiNode::new(UiNodeKind::Text, "Following").stable_node_id("following");
    let normal_row = UiNode::new(UiNodeKind::Column, "")
        .child(normal_node)
        .child(following.clone());
    let hovered_row = UiNode::new(UiNodeKind::Column, "")
        .child(hovered_node)
        .child(following);
    let normal_following_y = host
        .document_node_hits(&normal_row, area)
        .into_iter()
        .find(|hit| hit.node_id.as_str() == "following")
        .ok_or("normal following node must be hit-testable")?
        .rect
        .y;
    let hovered_following_y = host
        .document_node_hits(&hovered_row, area)
        .into_iter()
        .find(|hit| hit.node_id.as_str() == "following")
        .ok_or("hovered following node must be hit-testable")?
        .rect
        .y;
    assert_eq!(
        normal_following_y, hovered_following_y,
        "hover wrapper must retain the normal Text logical advance"
    );
    assert!(
        hovered_hit
            .semantic_node_id
            .as_ref()
            .is_some_and(|id| id.as_str() == node.node_id.0),
        "hovered text hit must retain its semantic id"
    );
    Ok(())
}
