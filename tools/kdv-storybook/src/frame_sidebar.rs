use super::{FrameRenderRequest, StorybookFrameRenderer};
use crate::canvas::Canvas;
use crate::frame_ui_surface::{render_ui_tree_for_theme_flag, sidebar_area};
use crate::layout::{
    SIDEBAR_WIDTH, preview_content_width, preview_viewport_height, sidebar_content_height,
    sidebar_content_width,
};
use crate::palette::StorybookPalette;
use crate::sidebar::{StorybookSidebar, StorybookSidebarRequest};

impl StorybookFrameRenderer {
    pub(crate) fn draw_sidebar(
        canvas: &mut Canvas,
        request: &FrameRenderRequest<'_>,
        palette: StorybookPalette,
    ) {
        canvas.fill_rect(
            0,
            0,
            SIDEBAR_WIDTH,
            request.height,
            palette.sidebar_background(),
        );
        let tree = StorybookSidebar::render(StorybookSidebarRequest {
            fixtures: request.fixtures,
            selected_index: request.selected_index,
            scene: request.scene,
            dark: request.dark,
            interaction: request.interaction,
            typography: request.typography,
            file_tree_state: request.file_tree_state.clone(),
            settings_state: request.settings_state,
            width: sidebar_content_width(),
            height: sidebar_content_height(request.height),
            preview_width: preview_content_width(request.width),
            preview_height: preview_viewport_height(request.height),
            scroll: request.sidebar_scroll,
        });
        render_ui_tree_for_theme_flag(canvas, tree.root(), sidebar_area(request), request.dark);
    }
}
