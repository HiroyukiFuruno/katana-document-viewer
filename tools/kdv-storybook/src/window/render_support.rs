use super::{StorybookError, StorybookWindow};

impl StorybookWindow {
    pub(crate) fn select_fixture_index_for_tests(&mut self, index: usize) {
        self.selected_index = index;
        self.reset_fixture_state();
    }

    pub(crate) fn sidebar_frame_cache_misses_for_tests(&self) -> usize {
        self.sidebar_frame_cache_misses
    }

    pub(crate) fn update_scene_for_tests(
        &mut self,
        width: usize,
        height: usize,
    ) -> Result<(), StorybookError> {
        self.update_scene(width, height)
    }

    pub(crate) fn render_canvas_for_tests(
        &mut self,
        width: usize,
        height: usize,
    ) -> crate::canvas::Canvas {
        self.render_canvas(width, height)
    }

    pub(crate) fn render_cached_scroll_canvas_scaled_for_tests(
        &mut self,
        width: usize,
        height: usize,
        scale: f32,
    ) -> Result<(), StorybookError> {
        if self.frame_cache_matches_scaled(width, height, scale) {
            self.redraw_cached_preview(width, height)?;
        } else {
            self.frame_cache = Some(self.render_frame_cache_scaled(width, height, scale));
            if let Some(frame) = self.frame_cache.as_mut() {
                frame.ensure_presented_frame(width, height);
            }
        }
        Ok(())
    }

    pub(crate) fn render_wheel_scroll_presented_frame_for_tests(
        &mut self,
        delta_y: f32,
        width: usize,
        height: usize,
        scale: f32,
    ) -> Result<(), StorybookError> {
        self.apply_preview_scroll(delta_y, height);
        self.clear_document_hover_state();
        self.render_cached_scroll_presented_frame_for_tests(width, height, scale)?;
        let Some(frame) = self.frame_cache.as_mut() else {
            return Err("frame cache missing after wheel scroll render".into());
        };
        let presented = frame.presented_frame(width, height);
        if presented.pixels().is_empty() {
            return Err("presented wheel scroll frame is empty".into());
        }
        Ok(())
    }
}
