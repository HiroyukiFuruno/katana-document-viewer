use super::*;

impl MediaControlFrameSupport {
    pub(in super::super) fn render_image_fixture_scene_with_action_hover(
        label: &str,
        scene: &PreviewScene,
        dark: bool,
        hovered_action_node_id: Option<&UiNodeId>,
    ) -> Canvas {
        Self::render_fixture_scene_with_action_hover(
            label,
            scene,
            dark,
            0.0,
            hovered_action_node_id,
        )
    }

    pub(in super::super) fn render_image_fixture_sidebar(
        label: &str,
        scene: &PreviewScene,
        dark: bool,
    ) -> Canvas {
        if label == "direct/kdv-icon.png" {
            let cache = if dark {
                &IMAGE_DARK_SIDEBAR
            } else {
                &IMAGE_LIGHT_SIDEBAR
            };
            return cached_canvas(cache, || Self::render_fixture_sidebar(label, scene, dark));
        }
        Self::render_fixture_sidebar(label, scene, dark)
    }

    pub(in super::super) fn render_image_fixture_scene_with_action_hover_and_sidebar(
        label: &str,
        scene: &PreviewScene,
        dark: bool,
        hovered_action_node_id: Option<&UiNodeId>,
        sidebar: &Canvas,
    ) -> Canvas {
        Self::render_fixture_scene_with_action_hover_and_sidebar(
            label,
            scene,
            dark,
            0.0,
            hovered_action_node_id,
            sidebar,
        )
    }

    pub(in super::super) fn render_code_scene_sidebar(scene: &PreviewScene, dark: bool) -> Canvas {
        let cache = if dark {
            &CODE_DARK_SIDEBAR
        } else {
            &CODE_LIGHT_SIDEBAR
        };
        cached_canvas(cache, || {
            Self::render_fixture_sidebar("katana/sample_basic.md", scene, dark)
        })
    }

    pub(in super::super) fn render_code_scene_with_scroll_action_hover_and_sidebar(
        scene: &PreviewScene,
        dark: bool,
        scroll_y: f32,
        hovered_action_node_id: Option<&UiNodeId>,
        sidebar: &Canvas,
    ) -> Canvas {
        Self::render_fixture_scene_with_action_hover_and_sidebar(
            "katana/sample_basic.md",
            scene,
            dark,
            scroll_y,
            hovered_action_node_id,
            sidebar,
        )
    }
}
