use super::{
    CODE_COPY_ACTION_ID, CODE_COPY_FIXTURE_LABEL, StorybookError, StorybookWindow,
    ViewerMediaControlKind, render_size_for_minifb_window,
};

impl StorybookWindow {
    pub(crate) fn run_window_code_copy_screenshot_smoke(mut self) -> Result<(), StorybookError> {
        self.select_fixture_for_window_smoke(CODE_COPY_FIXTURE_LABEL)?;
        let mut window = self.create_window()?;
        let (width, height) = render_size_for_minifb_window(&window);
        self.update_frame_size(width, height);
        self.update_scene_for_refresh(width, height)?;
        self.scroll_to_media_action_for_window_smoke(
            ViewerMediaControlKind::Code,
            CODE_COPY_ACTION_ID,
            width,
            height,
        )?;
        self.update_window_buffer(&mut window, width, height, true)?;
        let base = self.presented_frame_for_current_window(width, height)?;
        let pointer = self.host_media_action_pointer_for_window_smoke(
            ViewerMediaControlKind::Code,
            CODE_COPY_ACTION_ID,
            width,
            height,
        )?;

        if !self.update_document_hover_for_canvas_point(pointer.x, pointer.y, width, height) {
            return Err("window code copy screenshot smoke hover did not resolve action".into());
        }
        self.update_window_buffer(&mut window, width, height, true)?;
        let hovered = self.presented_frame_for_current_window(width, height)?;
        crate::window::window_clipboard_smoke::require_frame_diff(
            &base,
            &hovered,
            "window code copy screenshot smoke hover frame did not change",
        )?;
        crate::window::window_clipboard_smoke::write_stage_canvas_png(
            &self.args.screenshot_output,
            "hover",
            &hovered,
        )?;

        if !self.apply_canvas_click(pointer, width, height)? {
            return Err("window code copy screenshot smoke click did not dispatch".into());
        }
        if self.copied_code_node_ids.is_empty() {
            return Err(
                "window code copy screenshot smoke did not record copied code target".into(),
            );
        }
        self.update_scene_for_refresh(width, height)?;
        self.update_window_buffer(&mut window, width, height, true)?;
        let copied = self.presented_frame_for_current_window(width, height)?;
        crate::window::window_clipboard_smoke::require_frame_diff(
            &hovered,
            &copied,
            "window code copy screenshot smoke copied frame did not change",
        )?;
        crate::window::window_clipboard_smoke::write_stage_canvas_png(
            &self.args.screenshot_output,
            "copied",
            &copied,
        )?;
        crate::window::window_clipboard_smoke::write_canvas_png(
            &self.args.screenshot_output,
            &base,
        )?;
        println!(
            "storybook-window-code-copy-screenshot-smoke: ok path={} fixture={} stages=hover,copied copied_targets={}",
            self.args.screenshot_output.display(),
            CODE_COPY_FIXTURE_LABEL,
            self.copied_code_node_ids.len()
        );
        Ok(())
    }
}
