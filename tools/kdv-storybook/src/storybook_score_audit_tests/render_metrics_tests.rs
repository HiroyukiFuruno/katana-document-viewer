use super::*;

pub(super) fn render_scene(path: &str) -> Result<PreviewScene, Box<dyn std::error::Error>> {
    SceneBuilder::default().build(
        &storybook_fixture(path),
        viewport(),
        true,
        ViewerInteractionConfig::default(),
    )
}

pub(super) fn render_frame(path: &str, scene: &PreviewScene) -> Canvas {
    StorybookFrameRenderer::render(FrameRenderRequest {
        width: FRAME_WIDTH,
        height: FRAME_HEIGHT,
        fixtures: &[storybook_fixture(path)],
        selected_index: 0,
        scene: Some(scene),
        scroll_y: 0.0,
        sidebar_scroll: Default::default(),
        file_tree_state: Default::default(),
        settings_state: &Default::default(),
        dark: true,
        interaction: &ViewerInteractionConfig::default(),
        typography: Default::default(),
        last_command_label: "none",
        task_context_menu: None,
        hovered_node_id: None,
        hovered_action_node_id: None,
        animation_phase: 0,
    })
}

pub(super) fn visible_sidebar_pixels(canvas: &Canvas, palette: StorybookPalette) -> usize {
    let bg = palette.sidebar_background();
    let mut count = 0usize;

    for y in 0..canvas.height() {
        let row = y.saturating_mul(canvas.width());
        for x in 0..SIDEBAR_WIDTH_LAYOUT {
            if x < SIDEBAR_WIDTH_LAYOUT && canvas.pixels()[row + x] != bg {
                count += 1;
            }
        }
    }
    count
}

pub(super) fn rendered_around_point(
    canvas: &Canvas,
    center_x: i32,
    center_y: i32,
    radius: i32,
    background: u32,
) -> bool {
    let min_x = (center_x - radius).max(0);
    let max_x = (center_x + radius).min(canvas.width() as i32 - 1);
    let min_y = (center_y - radius).max(0);
    let max_y = (center_y + radius).min(canvas.height() as i32 - 1);

    for y in min_y..=max_y {
        let row = (y as usize).saturating_mul(canvas.width());
        for x in min_x..=max_x {
            let pixel = canvas.pixels()[row + x as usize];
            if pixel != background {
                return true;
            }
        }
    }
    false
}

pub(super) fn visible_text(node: &UiNode) -> String {
    let mut text = String::new();
    push_visible_text(&mut text, node);
    text
}

pub(super) fn push_visible_text(text: &mut String, node: &UiNode) {
    if !node.props().label.is_empty() {
        text.push_str(&node.props().label);
        text.push('\n');
    }
    for span in &node.props().text.spans {
        text.push_str(&span.text);
        text.push('\n');
    }
    for child in node.children() {
        push_visible_text(text, child);
    }
}
