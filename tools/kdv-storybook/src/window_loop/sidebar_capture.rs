use super::{
    StorybookError, StorybookMouseButton, StorybookPointer, StorybookSettingsField,
    StorybookWindow, render_size_for_minifb_window, sidebar_diagnostics,
};

impl StorybookWindow {
    pub(crate) fn run_window_sidebar_screenshot_smoke(mut self) -> Result<(), StorybookError> {
        let mut window = self
            .create_window()
            .map_err(|error| sidebar_diagnostics::context("create-window", error))?;
        let (width, height) = render_size_for_minifb_window(&window);
        self.update_frame_size(width, height);
        self.update_scene_for_refresh(width, height)
            .map_err(|error| sidebar_diagnostics::context("refresh-scene", error))?;
        self.update_window_buffer(&mut window, width, height, true)
            .map_err(|error| sidebar_diagnostics::context("update-window-buffer", error))?;
        let base = self
            .presented_frame_for_current_window(width, height)
            .map_err(|error| sidebar_diagnostics::context("capture-presented-frame", error))?;

        let (file_id, file_x, file_y) = self
            .sidebar_file_point_for_window_smoke(width, height)
            .map_err(|error| sidebar_diagnostics::context("find-file-target", error))?;
        if !self.update_sidebar_hover(Some((file_x, file_y)), width, height) {
            return Err(
                format!("window sidebar screenshot smoke file hover missing: {file_id}").into(),
            );
        }
        self.update_window_buffer(&mut window, width, height, true)
            .map_err(|error| sidebar_diagnostics::context("update-window-buffer", error))?;
        let file_hover = self
            .presented_frame_for_current_window(width, height)
            .map_err(|error| sidebar_diagnostics::context("capture-presented-frame", error))?;
        crate::window::window_clipboard_smoke::require_frame_diff(
            &base,
            &file_hover,
            "window sidebar screenshot smoke file hover frame did not change",
        )?;
        crate::window::window_clipboard_smoke::write_stage_canvas_png(
            &self.args.screenshot_output,
            "file-hover",
            &file_hover,
        )?;

        let file_pointer = StorybookPointer::new(file_x, file_y, StorybookMouseButton::Left);
        if !self
            .apply_canvas_click(file_pointer, width, height)
            .map_err(|error| sidebar_diagnostics::context("click-file", error))?
        {
            return Err(format!(
                "window sidebar screenshot smoke file click did not dispatch: {file_id}"
            )
            .into());
        }
        if self.catalog.fixtures[self.selected_index].label != file_id {
            return Err(format!(
                "window sidebar screenshot smoke file click selected `{}`, expected `{file_id}`",
                self.catalog.fixtures[self.selected_index].label
            )
            .into());
        }
        self.update_scene_for_refresh(width, height)
            .map_err(|error| sidebar_diagnostics::context("refresh-scene", error))?;
        self.update_window_buffer(&mut window, width, height, true)
            .map_err(|error| sidebar_diagnostics::context("update-window-buffer", error))?;
        let file_click = self
            .presented_frame_for_current_window(width, height)
            .map_err(|error| sidebar_diagnostics::context("capture-presented-frame", error))?;
        crate::window::window_clipboard_smoke::require_frame_diff(
            &file_hover,
            &file_click,
            "window sidebar screenshot smoke file click frame did not change",
        )?;
        crate::window::window_clipboard_smoke::write_stage_canvas_png(
            &self.args.screenshot_output,
            "file-click",
            &file_click,
        )?;

        let (setting_x, setting_y) = self
            .sidebar_settings_field_point_for_window_smoke(
                StorybookSettingsField::Hover,
                width,
                height,
            )
            .map_err(|error| sidebar_diagnostics::context("find-setting-target", error))?;
        if !self.update_sidebar_hover(Some((setting_x, setting_y)), width, height) {
            return Err("window sidebar screenshot smoke settings hover missing".into());
        }
        self.update_window_buffer(&mut window, width, height, true)
            .map_err(|error| sidebar_diagnostics::context("update-window-buffer", error))?;
        let settings_hover = self
            .presented_frame_for_current_window(width, height)
            .map_err(|error| sidebar_diagnostics::context("capture-presented-frame", error))?;
        crate::window::window_clipboard_smoke::require_frame_diff(
            &file_click,
            &settings_hover,
            "window sidebar screenshot smoke settings hover frame did not change",
        )?;
        crate::window::window_clipboard_smoke::write_stage_canvas_png(
            &self.args.screenshot_output,
            "settings-hover",
            &settings_hover,
        )?;

        let before_hover_setting = self.interaction.hover_highlight_enabled;
        let setting_pointer =
            StorybookPointer::new(setting_x, setting_y, StorybookMouseButton::Left);
        if !self
            .apply_canvas_click(setting_pointer, width, height)
            .map_err(|error| sidebar_diagnostics::context("click-setting", error))?
        {
            return Err("window sidebar screenshot smoke settings click did not dispatch".into());
        }
        if self.interaction.hover_highlight_enabled == before_hover_setting {
            return Err(
                "window sidebar screenshot smoke settings click did not toggle hover".into(),
            );
        }
        self.update_window_buffer(&mut window, width, height, true)
            .map_err(|error| sidebar_diagnostics::context("update-window-buffer", error))?;
        let settings_click = self
            .presented_frame_for_current_window(width, height)
            .map_err(|error| sidebar_diagnostics::context("capture-presented-frame", error))?;
        crate::window::window_clipboard_smoke::require_frame_diff(
            &settings_hover,
            &settings_click,
            "window sidebar screenshot smoke settings click frame did not change",
        )?;
        crate::window::window_clipboard_smoke::write_canvas_png(
            &self.args.screenshot_output,
            &settings_click,
        )?;
        crate::window::window_clipboard_smoke::write_stage_canvas_png(
            &self.args.screenshot_output,
            "settings-click",
            &settings_click,
        )?;
        println!(
            "storybook-window-sidebar-screenshot-smoke: ok path={} stages=file-hover,file-click,settings-hover,settings-click",
            self.args.screenshot_output.display()
        );
        Ok(())
    }
}
