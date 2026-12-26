use super::*;

impl MediaControlFrameSupport {
    pub(super) fn build_fixture_scene(
        label: &str,
        dark: bool,
        interaction: ViewerInteractionConfig,
    ) -> Result<PreviewScene, Box<dyn std::error::Error>> {
        shared_builder().build(&fixture(label), viewport(), dark, interaction)
    }

    pub(super) fn render_fixture_sidebar(label: &str, scene: &PreviewScene, dark: bool) -> Canvas {
        let selected_fixture = fixture(label);
        let fixtures = [selected_fixture];
        let settings_state = Default::default();
        let interaction = ViewerInteractionConfig::default();
        let request = FrameRenderRequest {
            width: FRAME_WIDTH,
            height: FRAME_HEIGHT,
            fixtures: &fixtures,
            selected_index: 0,
            scene: Some(scene),
            scroll_y: 0.0,
            sidebar_scroll: Default::default(),
            file_tree_state: Default::default(),
            settings_state: &settings_state,
            dark,
            interaction: &interaction,
            typography: Default::default(),
            last_command_label: "none",
            task_context_menu: None,
            hovered_node_id: None,
            hovered_action_node_id: None,
            animation_phase: 0,
        };
        StorybookFrameRenderer::render_sidebar(&request)
    }

    pub(super) fn render_fixture_scene_with_action_hover(
        label: &str,
        scene: &PreviewScene,
        dark: bool,
        scroll_y: f32,
        hovered_action_node_id: Option<&UiNodeId>,
    ) -> Canvas {
        let selected_fixture = fixture(label);
        let fixtures = [selected_fixture];
        let settings_state = Default::default();
        let interaction = ViewerInteractionConfig::default();
        StorybookFrameRenderer::render(FrameRenderRequest {
            width: FRAME_WIDTH,
            height: FRAME_HEIGHT,
            fixtures: &fixtures,
            selected_index: 0,
            scene: Some(scene),
            scroll_y,
            sidebar_scroll: Default::default(),
            file_tree_state: Default::default(),
            settings_state: &settings_state,
            dark,
            interaction: &interaction,
            typography: Default::default(),
            last_command_label: "none",
            task_context_menu: None,
            hovered_node_id: None,
            hovered_action_node_id,
            animation_phase: 0,
        })
    }

    pub(super) fn render_fixture_scene_with_action_hover_and_sidebar(
        label: &str,
        scene: &PreviewScene,
        dark: bool,
        scroll_y: f32,
        hovered_action_node_id: Option<&UiNodeId>,
        sidebar: &Canvas,
    ) -> Canvas {
        let selected_fixture = fixture(label);
        let fixtures = [selected_fixture];
        let settings_state = Default::default();
        let interaction = ViewerInteractionConfig::default();
        StorybookFrameRenderer::render_with_sidebar(
            FrameRenderRequest {
                width: FRAME_WIDTH,
                height: FRAME_HEIGHT,
                fixtures: &fixtures,
                selected_index: 0,
                scene: Some(scene),
                scroll_y,
                sidebar_scroll: Default::default(),
                file_tree_state: Default::default(),
                settings_state: &settings_state,
                dark,
                interaction: &interaction,
                typography: Default::default(),
                last_command_label: "none",
                task_context_menu: None,
                hovered_node_id: None,
                hovered_action_node_id,
                animation_phase: 0,
            },
            sidebar,
        )
    }
}
