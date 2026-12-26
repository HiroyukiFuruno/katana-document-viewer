use super::{StorybookError, StorybookWindow, render_size_for_minifb_window};

impl StorybookWindow {
    pub(crate) fn run_window_slideshow_screenshot_smoke(mut self) -> Result<(), StorybookError> {
        let mut window = self.create_window()?;
        let (width, height) = render_size_for_minifb_window(&window);
        self.update_frame_size(width, height);
        self.update_scene_for_refresh(width, height)?;
        self.update_window_buffer(&mut window, width, height, true)?;
        let document = self.presented_frame_for_current_window(width, height)?;

        if !self.apply_settings_field(
            crate::settings_action::StorybookSettingsField::Mode,
            width,
            height,
        )? {
            return Err("window slideshow screenshot smoke mode switch did not update".into());
        }
        self.update_scene_for_refresh(width, height)?;
        self.update_window_buffer(&mut window, width, height, true)?;
        let mode = self.presented_frame_for_current_window(width, height)?;
        crate::window::window_clipboard_smoke::require_frame_diff(
            &document,
            &mode,
            "window slideshow screenshot smoke mode frame did not change",
        )?;
        crate::window::window_clipboard_smoke::write_stage_canvas_png(
            &self.args.screenshot_output,
            "mode",
            &mode,
        )?;

        self.apply_slideshow_control_for_smoke(
            katana_document_viewer::ViewerSlideshowControlAction::NextPage,
            width,
            height,
        )?;
        self.update_window_buffer(&mut window, width, height, true)?;
        let next = self.presented_frame_for_current_window(width, height)?;
        crate::window::window_clipboard_smoke::require_frame_diff(
            &mode,
            &next,
            "window slideshow screenshot smoke next frame did not change",
        )?;
        crate::window::window_clipboard_smoke::write_stage_canvas_png(
            &self.args.screenshot_output,
            "next",
            &next,
        )?;

        self.apply_slideshow_control_for_smoke(
            katana_document_viewer::ViewerSlideshowControlAction::PreviousPage,
            width,
            height,
        )?;
        self.update_window_buffer(&mut window, width, height, true)?;
        let previous = self.presented_frame_for_current_window(width, height)?;
        crate::window::window_clipboard_smoke::require_frame_diff(
            &next,
            &previous,
            "window slideshow screenshot smoke previous frame did not change",
        )?;
        crate::window::window_clipboard_smoke::write_stage_canvas_png(
            &self.args.screenshot_output,
            "previous",
            &previous,
        )?;

        self.apply_slideshow_control_for_smoke(
            katana_document_viewer::ViewerSlideshowControlAction::Close,
            width,
            height,
        )?;
        self.update_scene_for_refresh(width, height)?;
        self.update_window_buffer(&mut window, width, height, true)?;
        let closed = self.presented_frame_for_current_window(width, height)?;
        crate::window::window_clipboard_smoke::require_frame_diff(
            &previous,
            &closed,
            "window slideshow screenshot smoke close frame did not change",
        )?;
        crate::window::window_clipboard_smoke::write_stage_canvas_png(
            &self.args.screenshot_output,
            "close",
            &closed,
        )?;
        crate::window::window_clipboard_smoke::write_canvas_png(
            &self.args.screenshot_output,
            &closed,
        )?;
        println!(
            "storybook-window-slideshow-screenshot-smoke: ok path={} stages=mode,next,previous,close",
            self.args.screenshot_output.display()
        );
        Ok(())
    }
}
