use super::*;

impl MediaControlFrameSupport {
    pub(in super::super) fn build_scene(
        dark: bool,
    ) -> Result<PreviewScene, Box<dyn std::error::Error>> {
        let cache = if dark {
            &DIAGRAM_DARK_SCENE
        } else {
            &DIAGRAM_LIGHT_SCENE
        };
        cached_scene(cache, || {
            Self::build_fixture_scene("direct/sample.md", dark, ViewerInteractionConfig::default())
        })
    }

    pub(in super::super) fn build_image_fixture_scene(
        label: &str,
        dark: bool,
    ) -> Result<PreviewScene, Box<dyn std::error::Error>> {
        if label == "direct/kdv-icon.png" {
            let cache = if dark {
                &IMAGE_DARK_SCENE
            } else {
                &IMAGE_LIGHT_SCENE
            };
            return cached_scene(cache, || {
                Self::build_fixture_scene(
                    label,
                    dark,
                    ViewerInteractionConfig {
                        image_controls_enabled: true,
                        ..ViewerInteractionConfig::default()
                    },
                )
            });
        }
        Self::build_fixture_scene(
            label,
            dark,
            ViewerInteractionConfig {
                image_controls_enabled: true,
                ..ViewerInteractionConfig::default()
            },
        )
    }

    pub(in super::super) fn build_code_scene(
        dark: bool,
    ) -> Result<PreviewScene, Box<dyn std::error::Error>> {
        let cache = if dark {
            &CODE_DARK_SCENE
        } else {
            &CODE_LIGHT_SCENE
        };
        cached_scene(cache, || {
            Self::build_fixture_scene(
                "katana/sample_basic.md",
                dark,
                ViewerInteractionConfig {
                    code_controls_enabled: true,
                    ..ViewerInteractionConfig::default()
                },
            )
        })
    }

    pub(in super::super) fn render_scene(scene: &PreviewScene, dark: bool) -> Canvas {
        Self::render_scene_with_action_hover(scene, dark, None)
    }

    pub(in super::super) fn render_scene_with_action_hover(
        scene: &PreviewScene,
        dark: bool,
        hovered_action_node_id: Option<&UiNodeId>,
    ) -> Canvas {
        Self::render_fixture_scene_with_action_hover(
            "direct/sample.md",
            scene,
            dark,
            0.0,
            hovered_action_node_id,
        )
    }

    pub(in super::super) fn render_scene_sidebar(scene: &PreviewScene, dark: bool) -> Canvas {
        let cache = if dark {
            &DIAGRAM_DARK_SIDEBAR
        } else {
            &DIAGRAM_LIGHT_SIDEBAR
        };
        cached_canvas(cache, || {
            Self::render_fixture_sidebar("direct/sample.md", scene, dark)
        })
    }

    pub(in super::super) fn render_scene_with_action_hover_and_sidebar(
        scene: &PreviewScene,
        dark: bool,
        hovered_action_node_id: Option<&UiNodeId>,
        sidebar: &Canvas,
    ) -> Canvas {
        Self::render_fixture_scene_with_action_hover_and_sidebar(
            "direct/sample.md",
            scene,
            dark,
            0.0,
            hovered_action_node_id,
            sidebar,
        )
    }
}
