use super::*;

pub(super) fn assert_diagram_control_click_and_hover() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_diagrams.md")?;
    let scene = sample_diagram_controls_scene()?;
    let hit = pointer_for_media_action(&scene, "fullscreen")?;

    storybook.scene = Some(scene);
    storybook.scroll_y = hit.scroll_y;
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(
            hit.pointer.x,
            hit.pointer.y,
            WINDOW_WIDTH,
            WINDOW_HEIGHT
        )
    );
    assert!(storybook.apply_canvas_click(hit.pointer, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    assert_eq!("diagram:fullscreen", storybook.last_command_label);
    let changed = storybook
        .diagram_viewports
        .values()
        .any(|state| *state != DiagramViewportState::default());
    assert!(changed, "diagram fullscreen click must update viewer state");
    Ok(())
}

pub(super) fn find_node_by_id<'a>(
    node: &'a UiNode,
    node_id: &katana_ui_core::render_model::UiNodeId,
) -> Option<&'a UiNode> {
    if node.id() == node_id {
        return Some(node);
    }
    node.children()
        .iter()
        .find_map(|child| find_node_by_id(child, node_id))
}
