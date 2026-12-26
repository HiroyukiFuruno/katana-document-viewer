use super::{
    DocumentPoint, StorybookMouse, StorybookMouseButton, StorybookPointer,
    StorybookTaskContextMenu, StorybookWindow, UiCursor, Window,
};

impl StorybookWindow {
    pub(in crate::window) fn apply_canvas_click(
        &mut self,
        pointer: StorybookPointer,
        width: usize,
        height: usize,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let fullscreen_diagram_active = self
            .scene
            .as_ref()
            .is_some_and(|scene| scene.fullscreen_diagram_active());
        if !fullscreen_diagram_active
            && pointer.button == StorybookMouseButton::Left
            && let Some(hit) = self.sidebar_hit(pointer, width, height)
        {
            return self.apply_sidebar_hit(hit, width, height);
        }
        if !fullscreen_diagram_active
            && pointer.button == StorybookMouseButton::Left
            && let Some(command) = self.context_menu_command(pointer)
        {
            self.apply_viewer_command(&command);
            self.last_command_label = StorybookMouse::command_label(&command).to_string();
            return Ok(true);
        }
        if !fullscreen_diagram_active
            && pointer.button == StorybookMouseButton::Left
            && self.apply_accordion(pointer, width, height)
        {
            return Ok(true);
        }
        let Some(scene) = self.scene.as_ref() else {
            return Ok(false);
        };
        if !fullscreen_diagram_active
            && pointer.button == StorybookMouseButton::Right
            && let Some(menu) =
                StorybookTaskContextMenu::open(scene, self.scroll_y, pointer, width, height)
        {
            self.task_context_menu = Some(menu);
            self.last_command_label = "task-context".to_string();
            return Ok(true);
        }
        let Some(command) =
            StorybookMouse::command_for_click(scene, self.scroll_y, pointer, width, height)
        else {
            return Ok(false);
        };
        self.apply_viewer_command(&command);
        self.last_command_label = StorybookMouse::command_label(&command).to_string();
        Ok(true)
    }

    pub(super) fn cursor_for_window(
        &self,
        window: &Window,
        width: usize,
        height: usize,
    ) -> UiCursor {
        let Some((x, y)) = self.current_canvas_mouse_position(window) else {
            return UiCursor::Default;
        };
        let sidebar_cursor = self.sidebar_cursor_for_canvas_point(x, y, width, height);
        if sidebar_cursor != UiCursor::Default {
            return sidebar_cursor;
        }
        if let Some(scene) = self.scene.as_ref()
            && DocumentPoint::from_scene_position(scene, x, y, self.scroll_y, width, height)
                .is_some()
        {
            self.document_cursor
        } else {
            UiCursor::Default
        }
    }

    #[cfg(test)]
    pub(in crate::window) fn cursor_for_canvas_point(
        &self,
        x: f32,
        y: f32,
        width: usize,
        height: usize,
    ) -> UiCursor {
        let sidebar_cursor = self.sidebar_cursor_for_canvas_point(x, y, width, height);
        if sidebar_cursor != UiCursor::Default {
            return sidebar_cursor;
        }
        let Some(scene) = self.scene.as_ref() else {
            return UiCursor::Default;
        };
        self.document_hover_state_for_scene(scene, x, y, width, height)
            .cursor
    }

    fn sidebar_cursor_for_canvas_point(
        &self,
        x: f32,
        y: f32,
        width: usize,
        height: usize,
    ) -> UiCursor {
        self.sidebar_interaction_for_canvas_point(x, y, width, height)
            .cursor
    }
}
