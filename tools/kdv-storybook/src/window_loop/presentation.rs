use super::{
    Canvas, FrameLoopChanges, StorybookError, StorybookFrameRenderer, StorybookWindow, Window,
    storybook_scale_factor,
};

impl StorybookWindow {
    pub(super) fn update_window_buffer_for_loop(
        &mut self,
        window: &mut Window,
        width: usize,
        height: usize,
        changes: FrameLoopChanges,
        animation_changed: bool,
    ) -> Result<(), minifb::Error> {
        let scale = storybook_scale_factor();
        if self.can_redraw_preview_only(width, height, changes, animation_changed) {
            self.redraw_cached_preview_for_presented_scroll(width, height)?;
        } else if changes.needs_redraw()
            || animation_changed
            || !self.frame_cache_matches_scaled(width, height, scale)
        {
            self.frame_cache = Some(self.render_frame_cache_scaled(width, height, scale));
        }
        let Some(frame) = self.frame_cache.as_mut() else {
            return Err(minifb::Error::UpdateFailed(
                "frame cache missing after rendering".to_string(),
            ));
        };
        let presented = frame.presented_frame(width, height);
        window.update_with_buffer(presented.pixels(), presented.width(), presented.height())
    }

    pub(super) fn update_window_buffer(
        &mut self,
        window: &mut Window,
        width: usize,
        height: usize,
        redraw_needed: bool,
    ) -> Result<(), minifb::Error> {
        let scale = storybook_scale_factor();
        if redraw_needed || !self.frame_cache_matches_scaled(width, height, scale) {
            self.frame_cache = Some(self.render_frame_cache_scaled(width, height, scale));
        }
        let Some(frame) = self.frame_cache.as_mut() else {
            return Err(minifb::Error::UpdateFailed(
                "frame cache missing after rendering".to_string(),
            ));
        };
        let presented = frame.presented_frame(width, height);
        window.update_with_buffer(presented.pixels(), presented.width(), presented.height())
    }

    fn can_redraw_preview_only(
        &self,
        width: usize,
        height: usize,
        changes: FrameLoopChanges,
        animation_changed: bool,
    ) -> bool {
        self.frame_cache_matches_scaled(width, height, storybook_scale_factor())
            && changes.can_redraw_preview_only(animation_changed)
    }

    pub(in crate::window) fn redraw_cached_preview_for_presented_scroll(
        &mut self,
        width: usize,
        height: usize,
    ) -> Result<(), minifb::Error> {
        let Some(mut frame) = self.frame_cache.take() else {
            return Err(minifb::Error::UpdateFailed(
                "frame cache missing before preview redraw".to_string(),
            ));
        };
        {
            let request = self.frame_render_request(width, height);
            let rendered_scroll_y = frame.rendered_scroll_y();
            let scroll_redraw =
                if self.text_selection_start.is_none() && self.text_selection_end.is_none() {
                    frame.ensure_presented_frame(width, height);
                    StorybookFrameRenderer::redraw_preview_scroll_delta_with_result(
                        frame.canvas_mut_preserving_presented(),
                        &request,
                        rendered_scroll_y,
                    )
                } else {
                    None
                };
            let can_scroll_redraw = scroll_redraw
                .is_some_and(|redraw| frame.update_presented_scroll_region(width, height, redraw));
            if scroll_redraw.is_none() || !can_scroll_redraw {
                frame.invalidate_presented();
                StorybookFrameRenderer::redraw_preview(frame.canvas_mut(), &request);
            }
            frame.set_rendered_scroll_y(self.scroll_y);
        }
        if self.text_selection_start.is_some() || self.text_selection_end.is_some() {
            self.draw_text_selection(frame.canvas_mut());
        }
        self.start_deferred_asset_job_for_current_viewport(width, height);
        self.frame_cache = Some(frame);
        Ok(())
    }

    pub(super) fn presented_frame_for_current_window(
        &mut self,
        width: usize,
        height: usize,
    ) -> Result<Canvas, StorybookError> {
        self.frame_cache
            .as_mut()
            .map(|frame| frame.presented_frame(width, height).clone())
            .ok_or_else(|| "window selection screenshot smoke frame cache missing".into())
    }

    pub(in crate::window) fn frame_cache_matches(&self, width: usize, height: usize) -> bool {
        self.frame_cache
            .as_ref()
            .is_some_and(|frame| frame.matches(width, height))
    }

    pub(in crate::window) fn frame_cache_matches_scaled(
        &self,
        width: usize,
        height: usize,
        scale: f32,
    ) -> bool {
        self.frame_cache
            .as_ref()
            .is_some_and(|frame| frame.matches_scaled(width, height, scale))
    }
}
