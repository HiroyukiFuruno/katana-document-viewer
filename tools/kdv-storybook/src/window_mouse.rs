use super::window_cursor;
use super::window_loop::render_size_for_window;
use super::window_sidebar_frame_cache::{
    StorybookSidebarFrameCacheKey, StorybookSidebarFrameCacheKeyInput,
    StorybookSidebarInteractionSurfaceCache,
};
use super::{
    StorybookDocumentInteractionSurfaceCache, StorybookPointerPosition,
    StorybookSidebarInteractionCache, StorybookWindow,
};
use crate::canvas::Canvas;
use crate::mouse::DocumentPoint;
use crate::mouse::StorybookHostActionHits;
use crate::mouse::task_context_menu::StorybookTaskContextMenu;
use crate::mouse::{
    StorybookHoverState, StorybookMouse, StorybookMouseButton, StorybookMouseCursor,
    StorybookPointer,
};
use crate::sidebar_hit::{SidebarHit, SidebarHitRequest, SidebarHitResult, SidebarInteraction};
use crate::window_coordinates;
use katana_ui_core::molecule::FileTreeAction;
use katana_ui_core::render_model::{UiCursor, UiNodeId};
use minifb::{MouseButton, Window};

impl StorybookWindow {
    fn context_menu_command(
        &mut self,
        pointer: StorybookPointer,
    ) -> Option<katana_document_viewer::ViewerCommand> {
        let menu = self.task_context_menu.take()?;
        menu.command_for_pointer(pointer)
    }

    pub(crate) fn current_canvas_mouse_position(&self, window: &Window) -> Option<(f32, f32)> {
        let (surface_width, surface_height) = self.current_surface_size(window);
        let (canvas_width, canvas_height) = self.current_canvas_size(window);
        window_coordinates::canvas_mouse_position(
            window,
            surface_width,
            surface_height,
            canvas_width,
            canvas_height,
        )
    }

    pub(crate) fn current_canvas_size(&self, window: &Window) -> (usize, usize) {
        self.frame_cache
            .as_ref()
            .map(|frame| (frame.width, frame.height))
            .unwrap_or_else(|| {
                let (width, height) = window.get_size();
                render_size_for_window(width, height)
            })
    }

    fn current_surface_size(&self, window: &Window) -> (usize, usize) {
        let window_size = window.get_size();
        input_surface_size_for_window_point(
            window_size,
            self.frame_cache.as_ref().map(|frame| frame.canvas()),
        )
    }
}

fn input_surface_size_for_window_point(
    window_size: (usize, usize),
    _frame_canvas: Option<&Canvas>,
) -> (usize, usize) {
    window_size
}

#[cfg(test)]
mod tests {
    use super::input_surface_size_for_window_point;
    use crate::canvas::Canvas;

    #[test]
    fn scaled_presented_frame_keeps_mouse_surface_in_window_coordinates() {
        let canvas = Canvas::new_scaled(1440, 920, 2.0, 0);

        assert_eq!(
            (1440, 920),
            input_surface_size_for_window_point((1440, 920), Some(&canvas))
        );
    }
}

#[path = "window_mouse/click.rs"]
mod click;
#[path = "window_mouse/document_hover.rs"]
mod document_hover;
#[path = "window_mouse/file_tree.rs"]
mod file_tree;
#[path = "window_mouse/pointer.rs"]
mod pointer;
#[path = "window_mouse/sidebar_hover.rs"]
mod sidebar_hover;
#[path = "window_mouse/sidebar_surface.rs"]
mod sidebar_surface;
