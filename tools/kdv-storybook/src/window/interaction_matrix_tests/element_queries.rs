use super::*;

pub(super) fn first_accordion_override_key(
    storybook: &super::super::StorybookWindow,
) -> Result<String, Box<dyn std::error::Error>> {
    storybook
        .accordion_open_overrides
        .keys()
        .next()
        .cloned()
        .ok_or_else(|| "accordion override missing".into())
}

pub(super) fn accordion_open_state(node: &UiNode, node_id: &str) -> Option<bool> {
    if node.kind() == UiNodeKind::Accordion && node.id().as_str() == node_id {
        return Some(node.props().interaction.open);
    }
    node.children()
        .iter()
        .find_map(|child| accordion_open_state(child, node_id))
}

pub(super) fn first_accordion_node_id(node: &UiNode) -> Option<String> {
    if node.kind() == UiNodeKind::Accordion {
        return Some(node.id().as_str().to_string());
    }
    node.children().iter().find_map(first_accordion_node_id)
}

pub(super) fn max_image_surface_display_width_milli(node: &UiNode) -> Option<u32> {
    let current = if node.kind() == UiNodeKind::ImageSurface {
        Some(node.props().image_surface.display_width_milli)
    } else {
        None
    };
    node.children()
        .iter()
        .filter_map(max_image_surface_display_width_milli)
        .chain(current)
        .max()
}

pub(super) fn visible_fullscreen_pixels(canvas: &crate::canvas::Canvas) -> usize {
    let background = canvas.pixels().first().copied().unwrap_or_default();
    canvas
        .pixels()
        .iter()
        .filter(|pixel| **pixel != background)
        .count()
}

pub(super) fn image_surface_debug_values(node: &UiNode) -> Vec<String> {
    let mut values = Vec::new();
    collect_image_surface_debug_values(node, &mut values);
    values
}

pub(super) fn collect_image_surface_debug_values(node: &UiNode, values: &mut Vec<String>) {
    if node.kind() == UiNodeKind::ImageSurface {
        values.push(format!(
            "{}:{}:{}",
            node.id().as_str(),
            node.props().state_id.as_str(),
            node.props().image_surface.display_width_milli
        ));
    }
    for child in node.children() {
        collect_image_surface_debug_values(child, values);
    }
}

pub(super) fn media_host_action_debug_values(
    tree: &katana_ui_core::render_model::UiTree,
) -> Vec<String> {
    katana_ui_core::render_model::UiHostActionPlan::collect_from_tree(tree)
        .into_iter()
        .filter_map(|plan| {
            crate::media_host_action::StorybookMediaHostAction::from_host_action_plan(&plan).map(
                |action| {
                    let viewer_action = action.into_viewer_action();
                    format!("{}:{}", viewer_action.node_id, viewer_action.command)
                },
            )
        })
        .collect()
}
