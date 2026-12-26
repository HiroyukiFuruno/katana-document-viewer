use super::{PreviewScene, StorybookError, StorybookWindow};

impl StorybookWindow {
    pub(crate) fn render_cached_scroll_presented_frame_for_tests(
        &mut self,
        width: usize,
        height: usize,
        scale: f32,
    ) -> Result<(), StorybookError> {
        if self.frame_cache_matches_scaled(width, height, scale) {
            self.redraw_cached_preview_for_presented_scroll(width, height)?;
        } else {
            self.frame_cache = Some(self.render_frame_cache_scaled(width, height, scale));
            if let Some(frame) = self.frame_cache.as_mut() {
                frame.ensure_presented_frame(width, height);
            }
        }
        Ok(())
    }

    pub(crate) fn present_cached_frame_for_tests(
        &mut self,
        width: usize,
        height: usize,
    ) -> Result<crate::canvas::Canvas, StorybookError> {
        let Some(frame) = self.frame_cache.as_mut() else {
            return Err("frame cache missing before presentation".into());
        };
        Ok(frame.presented_frame(width, height).clone())
    }

    pub(crate) fn cached_source_frame_for_tests(
        &self,
    ) -> Result<crate::canvas::Canvas, StorybookError> {
        let Some(frame) = self.frame_cache.as_ref() else {
            return Err("frame cache missing before source frame inspection".into());
        };
        Ok(frame.canvas().clone())
    }

    pub(crate) fn scroll_y_value_for_tests(&self) -> f32 {
        self.scroll_y
    }

    pub(crate) fn render_pending_wheel_scroll_presented_frame_for_tests(
        &mut self,
        delta_y: f32,
        width: usize,
        height: usize,
        scale: f32,
    ) -> Result<(), StorybookError> {
        self.update_loading_animation(true);
        self.render_wheel_scroll_presented_frame_for_tests(delta_y, width, height, scale)
    }

    pub(crate) fn scene_for_tests(&self) -> Option<&PreviewScene> {
        self.scene.as_ref()
    }

    pub(crate) fn scroll_y_for_tests(&mut self, value: f32) {
        self.scroll_y = value;
    }
}
