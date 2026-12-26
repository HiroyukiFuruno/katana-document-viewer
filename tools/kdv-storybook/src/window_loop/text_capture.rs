use super::{StorybookError, StorybookWindow, render_size_for_minifb_window};

impl StorybookWindow {
    pub(crate) fn run_window_selection_screenshot_smoke(mut self) -> Result<(), StorybookError> {
        let mut window = self.create_window()?;
        let (width, height) = render_size_for_minifb_window(&window);
        self.update_frame_size(width, height);
        self.update_scene_for_refresh(width, height)?;
        self.update_window_buffer(&mut window, width, height, true)?;
        let before = self.presented_frame_for_current_window(width, height)?;
        if !self.apply_text_selection_drag_for_smoke((0.0, 0.0), (width as f32, height as f32)) {
            return Err("window selection screenshot smoke drag path did not update".into());
        }
        self.update_window_buffer(&mut window, width, height, true)?;
        let after = self.presented_frame_for_current_window(width, height)?;
        if crate::window::window_clipboard_smoke::pixel_diff_count(&before, &after) == 0 {
            return Err("window selection screenshot smoke did not change presented frame".into());
        }
        let payload = self
            .selected_text_payload(width, height)
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| "window selection screenshot smoke payload missing".to_string())?;
        if !self.copy_selected_text_to_clipboard(width, height) {
            return Err("window selection screenshot smoke clipboard copy did not run".into());
        }
        let clipboard = crate::window::window_command::read_clipboard_text()?;
        if clipboard != payload {
            return Err("window selection screenshot smoke clipboard payload mismatch".into());
        }
        crate::window::window_clipboard_smoke::write_canvas_png(
            &self.args.screenshot_output,
            &after,
        )?;
        println!(
            "storybook-window-selection-screenshot-smoke: ok path={} bytes={} lines={}",
            self.args.screenshot_output.display(),
            payload.len(),
            payload.lines().count()
        );
        Ok(())
    }

    pub(crate) fn run_window_hover_screenshot_smoke(mut self) -> Result<(), StorybookError> {
        let fixture_label = self.args.window_smoke_fixture.clone();
        self.select_fixture_for_window_smoke(&fixture_label)?;
        let mut window = self.create_window()?;
        let (width, height) = render_size_for_minifb_window(&window);
        self.update_frame_size(width, height);
        self.update_scene_for_refresh(width, height)?;
        let (node_id, pointer) = self.document_hover_point_for_window_smoke(width, height)?;
        self.update_window_buffer(&mut window, width, height, true)?;
        let base = self.presented_frame_for_current_window(width, height)?;

        if !self.update_document_hover_for_canvas_point(pointer.x, pointer.y, width, height) {
            return Err(format!("window hover screenshot smoke target missing: {node_id}").into());
        }
        self.update_window_buffer(&mut window, width, height, true)?;
        let hovered = self.presented_frame_for_current_window(width, height)?;
        crate::window::window_clipboard_smoke::require_frame_diff(
            &base,
            &hovered,
            "window hover screenshot smoke frame did not change",
        )?;
        crate::window::window_clipboard_smoke::write_stage_canvas_png(
            &self.args.screenshot_output,
            "hover",
            &hovered,
        )?;
        crate::window::window_clipboard_smoke::write_canvas_png(
            &self.args.screenshot_output,
            &base,
        )?;
        println!(
            "storybook-window-hover-screenshot-smoke: ok path={} node={node_id} stages=hover",
            self.args.screenshot_output.display()
        );
        Ok(())
    }

    pub(crate) fn run_window_footnote_screenshot_smoke(mut self) -> Result<(), StorybookError> {
        self.select_fixture_for_window_smoke("katana/sample.md")?;
        let mut window = self.create_window()?;
        let (width, height) = render_size_for_minifb_window(&window);
        self.update_frame_size(width, height);
        self.update_scene_for_refresh(width, height)?;
        let (target_y, pointer) =
            self.footnote_reference_point_for_window_smoke("[1]", "#fn-1", width, height)?;
        self.update_window_buffer(&mut window, width, height, true)?;
        let reference = self.presented_frame_for_current_window(width, height)?;
        crate::window::window_clipboard_smoke::write_stage_canvas_png(
            &self.args.screenshot_output,
            "reference",
            &reference,
        )?;

        if !self.apply_canvas_click(pointer, width, height)? {
            return Err("window footnote screenshot smoke click did not dispatch".into());
        }
        self.update_window_buffer(&mut window, width, height, true)?;
        let definition = self.presented_frame_for_current_window(width, height)?;
        crate::window::window_clipboard_smoke::require_frame_diff(
            &reference,
            &definition,
            "window footnote screenshot smoke frame did not change",
        )?;
        self.require_document_y_visible_for_window_smoke(target_y, width, height)?;
        crate::window::window_clipboard_smoke::write_stage_canvas_png(
            &self.args.screenshot_output,
            "definition",
            &definition,
        )?;
        crate::window::window_clipboard_smoke::write_canvas_png(
            &self.args.screenshot_output,
            &definition,
        )?;
        println!(
            "storybook-window-footnote-screenshot-smoke: ok path={} stages=reference,definition target_y={target_y:.1}",
            self.args.screenshot_output.display()
        );
        Ok(())
    }

    pub(crate) fn run_window_table_screenshot_smoke(mut self) -> Result<(), StorybookError> {
        self.select_fixture_for_window_smoke("katana/sample.md")?;
        let mut window = self.create_window()?;
        let (width, height) = render_size_for_minifb_window(&window);
        self.update_frame_size(width, height);
        self.update_scene_for_refresh(width, height)?;
        let table_y = self.scroll_to_table_for_window_smoke(width, height)?;
        self.update_window_buffer(&mut window, width, height, true)?;
        let table = self.presented_frame_for_current_window(width, height)?;
        self.require_document_y_visible_for_window_smoke(table_y, width, height)?;
        crate::window::window_clipboard_smoke::write_canvas_png(
            &self.args.screenshot_output,
            &table,
        )?;
        println!(
            "storybook-window-table-screenshot-smoke: ok path={} table_y={table_y:.1}",
            self.args.screenshot_output.display()
        );
        Ok(())
    }
}
