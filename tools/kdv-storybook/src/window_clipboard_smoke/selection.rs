use super::{StorybookError, StorybookWindow, pixel_diff_count, write_canvas_png};

impl StorybookWindow {
    pub(crate) fn run_clipboard_smoke(mut self) -> Result<(), StorybookError> {
        let width = self.args.width;
        let height = self.args.height;
        self.update_frame_size(width, height);
        self.update_scene(width, height)?;
        self.text_selection_start = Some((0, 0));
        self.text_selection_end = Some((width, height));
        self.frame_cache = None;
        let payload = self
            .selected_text_payload(width, height)
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| "clipboard smoke selection payload missing".to_string())?;
        crate::window::window_command::write_clipboard_text(&payload)?;
        println!(
            "storybook-clipboard-smoke: ok bytes={} lines={}",
            payload.len(),
            payload.lines().count()
        );
        Ok(())
    }

    pub(crate) fn run_clipboard_keyboard_smoke(mut self) -> Result<(), StorybookError> {
        let width = self.args.width;
        let height = self.args.height;
        self.update_frame_size(width, height);
        self.update_scene(width, height)?;
        self.text_selection_start = Some((0, 0));
        self.text_selection_end = Some((width, height));
        self.frame_cache = None;
        if !self.copy_selected_text_to_clipboard(width, height) {
            return Err("clipboard keyboard smoke copy path did not write payload".into());
        }
        let payload = self
            .selected_text_payload(width, height)
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| "clipboard keyboard smoke selection payload missing".to_string())?;
        println!(
            "storybook-clipboard-keyboard-smoke: ok bytes={} lines={}",
            payload.len(),
            payload.lines().count()
        );
        Ok(())
    }

    pub(crate) fn run_clipboard_drag_smoke(mut self) -> Result<(), StorybookError> {
        let width = self.args.width;
        let height = self.args.height;
        self.update_frame_size(width, height);
        self.update_scene(width, height)?;
        if !self.apply_text_selection_drag_for_smoke((0.0, 0.0), (width as f32, height as f32)) {
            return Err("clipboard drag smoke selection path did not update".into());
        }
        if !self.copy_selected_text_to_clipboard(width, height) {
            return Err("clipboard drag smoke copy path did not write payload".into());
        }
        let payload = self
            .selected_text_payload(width, height)
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| "clipboard drag smoke selection payload missing".to_string())?;
        println!(
            "storybook-clipboard-drag-smoke: ok bytes={} lines={}",
            payload.len(),
            payload.lines().count()
        );
        Ok(())
    }

    pub(crate) fn run_selection_screenshot_smoke(mut self) -> Result<(), StorybookError> {
        let width = self.args.width;
        let height = self.args.height;
        let output = self.args.screenshot_output.clone();
        self.update_frame_size(width, height);
        self.update_scene(width, height)?;
        let base = self.render_canvas(width, height);
        if !self.apply_text_selection_drag_for_smoke((0.0, 0.0), (width as f32, height as f32)) {
            return Err("selection screenshot smoke drag path did not update".into());
        }
        let selected = self.render_canvas(width, height);
        let changed = pixel_diff_count(&base, &selected);
        if changed == 0 {
            return Err("selection screenshot smoke did not change frame pixels".into());
        }
        write_canvas_png(&output, &selected)?;
        println!(
            "storybook-selection-screenshot-smoke: ok path={} changed_pixels={changed}",
            output.display()
        );
        Ok(())
    }
}
