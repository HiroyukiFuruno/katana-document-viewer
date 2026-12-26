use super::*;

pub(super) fn render_fixture(path: &str) -> Result<RenderedFixture, Box<dyn std::error::Error>> {
    let fixture = fixture(path);
    let scene = PreviewBuilder::default().build(
        &fixture,
        ViewerViewport {
            width: PREVIEW_WIDTH,
            height: PREVIEW_HEIGHT,
        },
        true,
        ViewerInteractionConfig::default(),
    )?;
    let height = frame_height(&scene);
    let canvas = StorybookFrameRenderer::render(FrameRenderRequest {
        width: FRAME_WIDTH,
        height,
        fixtures: &[fixture],
        selected_index: 0,
        scene: Some(&scene),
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
    });
    Ok(RenderedFixture { canvas, scene })
}

pub(super) fn render_scene_with_scroll(
    fixture: &StorybookFixture,
    scene: &PreviewScene,
    height: usize,
    scroll_y: f32,
) -> Canvas {
    StorybookFrameRenderer::render(FrameRenderRequest {
        width: FRAME_WIDTH,
        height,
        fixtures: std::slice::from_ref(fixture),
        selected_index: 0,
        scene: Some(scene),
        scroll_y,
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

pub(super) fn frame_height(scene: &PreviewScene) -> usize {
    scene
        .surface
        .as_ref()
        .map(|surface| surface.height as usize + crate::layout::HEADER_HEIGHT + 96)
        .unwrap_or(FRAME_HEIGHT)
        .max(FRAME_HEIGHT)
}
