use super::{Canvas, DiagramSmokeAction, StorybookError, StorybookWindow, Window};

impl StorybookWindow {
    pub(super) fn apply_diagram_action_for_window_smoke(
        &mut self,
        window: &mut Window,
        action: &DiagramSmokeAction,
        width: usize,
        height: usize,
        before: &Canvas,
    ) -> Result<Canvas, StorybookError> {
        self.scroll_to_host_action_for_window_smoke(action.command, width, height)?;
        self.clear_document_hover_state();
        self.update_window_buffer(window, width, height, true)?;
        let unhovered = self.presented_frame_for_current_window(width, height)?;
        let pointer = self.host_action_pointer_for_window_smoke(action.command, width, height)?;
        if !self.update_document_hover_for_canvas_point(pointer.x, pointer.y, width, height) {
            return Err(format!(
                "window diagram screenshot smoke hover did not resolve action: {}",
                action.command
            )
            .into());
        }
        self.update_window_buffer(window, width, height, true)?;
        let hovered = self.presented_frame_for_current_window(width, height)?;
        crate::window::window_clipboard_smoke::require_frame_diff(
            &unhovered,
            &hovered,
            &format!(
                "window diagram screenshot smoke {} hover frame did not change",
                action.command
            ),
        )?;
        crate::window::window_clipboard_smoke::write_stage_canvas_png(
            &self.args.screenshot_output,
            &format!("hover-{}", action.stage),
            &hovered,
        )?;
        let before_viewports = self.diagram_viewports.clone();
        if !self.apply_canvas_click(pointer, width, height)? {
            return Err(format!(
                "window diagram screenshot smoke action did not dispatch: {}",
                action.command
            )
            .into());
        }
        self.update_full_height_diagram_scene_for_window_smoke(width, height)?;
        self.update_window_buffer(window, width, height, true)?;
        let after = self.presented_frame_for_current_window(width, height)?;
        if self.diagram_viewports == before_viewports {
            return Err(format!(
                "window diagram screenshot smoke action did not update viewport state: {}",
                action.command
            )
            .into());
        }
        let requires_frame_diff = self.diagram_smoke_requires_frame_diff(action);
        if requires_frame_diff {
            crate::window::window_clipboard_smoke::require_frame_diff(
                before,
                &after,
                &format!(
                    "window diagram screenshot smoke {} frame did not change",
                    action.command
                ),
            )?;
            crate::window::window_clipboard_smoke::write_stage_canvas_png(
                &self.args.screenshot_output,
                action.stage,
                &after,
            )?;
        }
        if !requires_frame_diff {
            crate::window::window_clipboard_smoke::write_stage_canvas_png(
                &self.args.screenshot_output,
                action.stage,
                &after,
            )?;
        }
        Ok(after)
    }
}
