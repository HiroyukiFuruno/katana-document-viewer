#[cfg(test)]
use super::cached_test_sidebar;
use super::{FrameRenderRequest, StorybookFrameRenderer};

use crate::canvas::{Canvas, CanvasBlitRequest, SurfaceArea};
use crate::catalog::StorybookFixture;
use crate::frame_ui_surface::render_ui_tree_with_theme;
use crate::layout::SIDEBAR_WIDTH;
use crate::palette::StorybookPalette;
use crate::sidebar::StorybookSidebarScroll;
use crate::sidebar_settings_state::StorybookSettingsState;
use katana_document_viewer::{ViewerInteractionConfig, ViewerTypographyConfig};
use katana_ui_core::molecule::FileTreeState;
use katana_ui_core::render_model::{UiNode, UiNodeKind};
use katana_ui_core::theme::ThemeSnapshot;

impl StorybookFrameRenderer {
    pub fn prewarm() {
        static PREWARMED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
        PREWARMED.get_or_init(|| {
            let fixtures = [StorybookFixture {
                label: "prewarm.md".to_string(),
                path: std::path::PathBuf::new(),
            }];
            let settings_state = StorybookSettingsState::default();
            let interaction = ViewerInteractionConfig::default();
            let request = FrameRenderRequest {
                width: 320,
                height: 180,
                fixtures: &fixtures,
                selected_index: 0,
                scene: None,
                scroll_y: 0.0,
                sidebar_scroll: StorybookSidebarScroll::default(),
                file_tree_state: FileTreeState::default(),
                settings_state: &settings_state,
                dark: true,
                interaction: &interaction,
                typography: ViewerTypographyConfig::default(),
                last_command_label: "none",
                task_context_menu: None,
                hovered_node_id: None,
                hovered_action_node_id: None,
                animation_phase: 0,
            };
            let sidebar = Self::render_sidebar(&request);
            let _ = Self::render_with_sidebar(request, &sidebar);
        });
    }

    pub fn prewarm_theme(theme: &ThemeSnapshot) {
        let mut canvas = Canvas::new(1, 1, 0);
        let root = UiNode::new(UiNodeKind::Stack, "theme-prewarm");
        render_ui_tree_with_theme(
            &mut canvas,
            &root,
            SurfaceArea {
                x: 0,
                y: 0,
                width: 1,
                height: 1,
                scroll_y: 0.0,
            },
            theme,
        );
    }

    #[cfg(test)]
    pub fn render(request: FrameRenderRequest<'_>) -> Canvas {
        let sidebar = cached_test_sidebar(&request);
        Self::render_with_sidebar(request, &sidebar)
    }

    pub fn render_sidebar(request: &FrameRenderRequest<'_>) -> Canvas {
        Self::render_sidebar_scaled(request, 1.0)
    }

    pub fn render_sidebar_scaled(request: &FrameRenderRequest<'_>, scale: f32) -> Canvas {
        let palette = StorybookPalette::new(request.dark);
        let mut canvas = Canvas::new_scaled(
            SIDEBAR_WIDTH,
            request.height,
            scale,
            palette.sidebar_background(),
        );
        Self::draw_sidebar(&mut canvas, request, palette);
        canvas
    }

    pub fn render_with_sidebar(request: FrameRenderRequest<'_>, sidebar: &Canvas) -> Canvas {
        let palette = StorybookPalette::new(request.dark);
        let mut canvas = Canvas::new(request.width, request.height, palette.background());
        canvas.blit_canvas(
            sidebar,
            CanvasBlitRequest {
                dest_x: 0,
                dest_y: 0,
                width: sidebar.width(),
                height: sidebar.height(),
                source_y: 0,
            },
        );
        Self::draw_header(&mut canvas, &request, palette);
        Self::draw_preview(&mut canvas, &request, palette);
        Self::draw_context_menu(&mut canvas, &request);
        canvas
    }

    #[cfg(test)]
    pub fn render_scaled(request: FrameRenderRequest<'_>, scale: f32) -> Canvas {
        let sidebar = Self::render_sidebar_scaled(&request, scale);
        Self::render_scaled_with_sidebar(request, &sidebar, scale)
    }

    pub fn render_scaled_with_sidebar(
        request: FrameRenderRequest<'_>,
        sidebar: &Canvas,
        scale: f32,
    ) -> Canvas {
        if scale <= 1.0 {
            return Self::render_with_sidebar(request, sidebar);
        }
        let palette = StorybookPalette::new(request.dark);
        let mut canvas =
            Canvas::new_scaled(request.width, request.height, scale, palette.background());
        canvas.blit_canvas(
            sidebar,
            CanvasBlitRequest {
                dest_x: 0,
                dest_y: 0,
                width: sidebar.width(),
                height: sidebar.height(),
                source_y: 0,
            },
        );
        Self::draw_header(&mut canvas, &request, palette);
        Self::draw_preview_direct(&mut canvas, &request, palette);
        Self::draw_context_menu(&mut canvas, &request);
        canvas
    }

    pub fn redraw_preview(canvas: &mut Canvas, request: &FrameRenderRequest<'_>) {
        let palette = StorybookPalette::new(request.dark);
        Self::draw_preview_direct(canvas, request, palette);
    }
}
