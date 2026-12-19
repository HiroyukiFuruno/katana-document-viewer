pub(crate) use mouse_accordion::StorybookMouseAccordion;
pub(crate) use mouse_cursor::{StorybookHoverState, StorybookMouseCursor};
pub(crate) use mouse_document_point::DocumentPoint;
pub(crate) use mouse_host_action::{StorybookHostActionHits, StorybookHostActionRouter};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StorybookMouseButton {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct StorybookPointer {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) button: StorybookMouseButton,
}

#[derive(Debug, Default)]
pub(crate) struct StorybookMouseState {
    left_down: bool,
    right_down: bool,
}

pub(crate) struct StorybookMouse;

impl StorybookPointer {
    pub(crate) fn new(x: f32, y: f32, button: StorybookMouseButton) -> Self {
        Self { x, y, button }
    }
}

impl StorybookMouseState {
    pub(crate) fn pressed(
        &mut self,
        left_down: bool,
        right_down: bool,
    ) -> Option<StorybookMouseButton> {
        let pressed = if left_down && !self.left_down {
            Some(StorybookMouseButton::Left)
        } else if right_down && !self.right_down {
            Some(StorybookMouseButton::Right)
        } else {
            None
        };
        self.left_down = left_down;
        self.right_down = right_down;
        pressed
    }
}

#[path = "mouse_accordion.rs"]
mod mouse_accordion;
#[path = "mouse_commands.rs"]
mod mouse_commands;
#[path = "mouse_cursor.rs"]
mod mouse_cursor;
#[path = "mouse_document_point.rs"]
mod mouse_document_point;
#[path = "mouse_host_action.rs"]
mod mouse_host_action;
#[path = "mouse_media.rs"]
mod mouse_media;
#[path = "mouse_task.rs"]
mod mouse_task;
#[path = "mouse_task_context_menu.rs"]
pub(crate) mod task_context_menu;

#[cfg(test)]
#[path = "mouse_code_tests.rs"]
mod code_tests;
#[cfg(test)]
#[path = "mouse_cursor_tests.rs"]
mod cursor_tests;
#[cfg(test)]
#[path = "mouse_hit_alignment_tests.rs"]
mod hit_alignment_tests;
#[cfg(test)]
#[path = "mouse_test_support.rs"]
pub(crate) mod mouse_test_support;
#[cfg(test)]
#[path = "mouse_state_tests.rs"]
mod state_tests;
#[cfg(test)]
#[path = "mouse_tests.rs"]
mod tests;
