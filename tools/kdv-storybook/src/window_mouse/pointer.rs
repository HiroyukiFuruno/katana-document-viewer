use super::{
    MouseButton, StorybookPointer, StorybookPointerPosition, StorybookWindow, Window, window_cursor,
};

impl StorybookWindow {
    pub(in crate::window) fn update_pointer_position(&mut self, window: &Window) -> bool {
        let raw = self.current_canvas_mouse_position(window);
        let (width, height) = self.current_canvas_size(window);
        let next = raw.map(|(x, y)| StorybookPointerPosition::new(x, y));
        let pointer_changed = self.pointer_position != next;
        self.pointer_position = next;
        let sidebar_hover_changed = self.update_sidebar_hover(raw, width, height);
        pointer_changed || sidebar_hover_changed
    }

    pub(in crate::window) fn apply_cursor(&self, window: &mut Window) {
        let (width, height) = self.current_canvas_size(window);
        let cursor = self.cursor_for_window(window, width, height);
        window_cursor::apply_cursor_style(window, cursor);
    }

    pub(in crate::window) fn apply_hover(&mut self, window: &Window) -> bool {
        let (width, height) = self.current_canvas_size(window);
        let Some((x, y)) = self.current_canvas_mouse_position(window) else {
            return self.clear_document_hover_state();
        };
        let next = self.cached_document_hover_state_for_canvas_point(x, y, width, height);
        self.apply_document_hover_state(next)
    }

    pub(in crate::window) fn apply_mouse(
        &mut self,
        window: &Window,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let left_down = window.get_mouse_down(MouseButton::Left);
        let raw_position = self.current_canvas_mouse_position(window);
        let pressed = self
            .mouse
            .pressed(left_down, window.get_mouse_down(MouseButton::Right));
        let fullscreen_drag_changed =
            self.update_fullscreen_diagram_drag(left_down, raw_position, pressed);
        let (width, height) = self.current_canvas_size(window);
        let document_diagram_drag_consumed =
            self.update_document_diagram_drag(left_down, raw_position, pressed, width, height);
        let selection_changed =
            if self.fullscreen_diagram_active() || document_diagram_drag_consumed {
                false
            } else {
                self.update_text_selection(left_down, raw_position)
            };
        let Some(button) = pressed else {
            return Ok(selection_changed
                || fullscreen_drag_changed
                || document_diagram_drag_consumed);
        };
        let Some((x, y)) = raw_position else {
            return Ok(selection_changed
                || fullscreen_drag_changed
                || document_diagram_drag_consumed);
        };
        let pointer = StorybookPointer::new(x, y, button);
        Ok(self.apply_canvas_click(pointer, width, height)?
            || selection_changed
            || fullscreen_drag_changed
            || document_diagram_drag_consumed)
    }

    fn update_text_selection(&mut self, left_down: bool, pointer: Option<(f32, f32)>) -> bool {
        if !self.interaction.selection_enabled {
            if self.text_selection_start.is_none()
                && self.text_selection_end.is_none()
                && !self.text_selection_active
            {
                return false;
            }
            self.text_selection_start = None;
            self.text_selection_end = None;
            self.text_selection_active = false;
            self.frame_cache = None;
            return true;
        }
        if !left_down {
            if self.text_selection_active {
                self.text_selection_active = false;
                if self.text_selection_start == self.text_selection_end {
                    self.text_selection_start = None;
                    self.text_selection_end = None;
                }
                return true;
            }
            return false;
        }
        let Some((x, y)) = pointer else {
            return false;
        };
        let point = (x.round().max(0.0) as usize, y.round().max(0.0) as usize);
        let mut changed = false;
        if !self.text_selection_active {
            self.text_selection_start = Some(point);
            self.text_selection_active = true;
            changed = true;
        }
        if self.text_selection_end != Some(point) {
            self.text_selection_end = Some(point);
            changed = true;
        }
        if changed {
            self.frame_cache = None;
        }
        changed
    }

    pub(in crate::window) fn apply_text_selection_drag_for_smoke(
        &mut self,
        start: (f32, f32),
        end: (f32, f32),
    ) -> bool {
        let mut changed = self.update_text_selection(true, Some(start));
        changed |= self.update_text_selection(true, Some(end));
        changed |= self.update_text_selection(false, Some(end));
        changed
    }
}
