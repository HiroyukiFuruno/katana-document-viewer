use super::*;

impl FrameInteractionTestSupport {
    pub(super) fn build_scene_with_mode(
        path: &str,
        mode: ViewerMode,
    ) -> Result<PreviewScene, Box<dyn std::error::Error>> {
        Self::builder().build_with_mode(
            &Self::fixture(path),
            Self::viewport(),
            true,
            ViewerInteractionConfig::default(),
            mode,
        )
    }

    pub(super) fn build_scene_with_search(
        path: &str,
        search: katana_document_viewer::ViewerSearchState,
    ) -> Result<PreviewScene, Box<dyn std::error::Error>> {
        Self::builder().build_with_mode_and_search(
            &Self::fixture(path),
            Self::viewport(),
            true,
            ViewerInteractionConfig::default(),
            ViewerMode::Document,
            search,
        )
    }

    pub(super) fn build_scene_with_interaction(
        path: &str,
        interaction: ViewerInteractionConfig,
    ) -> Result<PreviewScene, Box<dyn std::error::Error>> {
        Self::builder().build(&Self::fixture(path), Self::viewport(), true, interaction)
    }

    pub(super) fn builder() -> PreviewBuilder {
        SHARED_PREVIEW_BUILDER.with(Clone::clone)
    }

    pub(super) fn render_scene(path: &str, scene: &PreviewScene) -> Canvas {
        Self::render_scene_with_hover(path, scene, "")
    }

    pub(super) fn render_scene_with_hover(
        path: &str,
        scene: &PreviewScene,
        hovered_node_id: &str,
    ) -> Canvas {
        Self::render_scene_with_hover_and_scroll(path, scene, hovered_node_id, 0.0)
    }

    pub(super) fn render_scene_with_action_hover(
        path: &str,
        scene: &PreviewScene,
        hovered_action_node_id: &UiNodeId,
    ) -> Canvas {
        Self::render_scene_with_hover_request(path, scene, "", 0.0, Some(hovered_action_node_id))
    }

    pub(super) fn render_scene_with_hover_and_scroll(
        path: &str,
        scene: &PreviewScene,
        hovered_node_id: &str,
        scroll_y: f32,
    ) -> Canvas {
        Self::render_scene_with_hover_request(path, scene, hovered_node_id, scroll_y, None)
    }

    pub(super) fn render_scene_with_hover_request(
        path: &str,
        scene: &PreviewScene,
        hovered_node_id: &str,
        scroll_y: f32,
        hovered_action_node_id: Option<&UiNodeId>,
    ) -> Canvas {
        StorybookFrameRenderer::render(FrameRenderRequest {
            width: FRAME_WIDTH,
            height: FRAME_HEIGHT,
            fixtures: &[Self::fixture(path)],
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
            hovered_node_id: (!hovered_node_id.is_empty()).then_some(hovered_node_id),
            hovered_action_node_id,
            animation_phase: 0,
        })
    }

    pub(super) fn preview_pixel_count(canvas: &Canvas) -> usize {
        StorybookFramePixelGuard::preview_content_pixel_count(canvas, true)
    }

    pub(super) fn viewport() -> ViewerViewport {
        ViewerViewport {
            width: preview_content_width(FRAME_WIDTH) as f32,
            height: PREVIEW_HEIGHT,
        }
    }

    pub(super) fn fixture(path: &str) -> StorybookFixture {
        StorybookFixture {
            label: path.to_string(),
            path: PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join(format!("../../assets/fixtures/{path}")),
        }
    }
}
