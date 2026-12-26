use super::{
    Canvas, StorybookFrameCache, StorybookFrameRenderer, StorybookPresentation, StorybookWindow,
};

impl StorybookWindow {
    pub(in crate::window) fn redraw_cached_preview(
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
            if scroll_redraw.is_some() && !can_scroll_redraw {
                frame.invalidate_presented();
            }
            if scroll_redraw.is_none() {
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

    pub(super) fn presented_frame(
        frame: &StorybookFrameCache,
        width: usize,
        height: usize,
    ) -> Canvas {
        let fill = frame.pixels().first().copied().unwrap_or_default();
        StorybookPresentation::present_frame_for_window(frame.canvas(), width, height, fill)
    }

    pub(in crate::window) fn presented_frame_buffer(
        frame: &StorybookFrameCache,
        width: usize,
        height: usize,
    ) -> Canvas {
        Self::presented_frame(frame, width, height)
    }
}
