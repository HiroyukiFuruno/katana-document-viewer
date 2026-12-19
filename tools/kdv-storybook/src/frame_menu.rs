use super::{FrameRenderRequest, StorybookFrameRenderer};
use crate::canvas::{Canvas, SurfaceArea};
use crate::frame_ui_surface::render_ui_tree_for_theme_flag;

impl StorybookFrameRenderer {
    pub(crate) fn draw_context_menu(canvas: &mut Canvas, request: &FrameRenderRequest<'_>) {
        if let Some(menu) = request.task_context_menu {
            render_ui_tree_for_theme_flag(
                canvas,
                menu.node(),
                SurfaceArea {
                    x: 0,
                    y: 0,
                    width: request.width,
                    height: request.height,
                    scroll_y: 0.0,
                },
                request.dark,
            );
        }
    }
}
