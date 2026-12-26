use super::{Duration, Instant, StorybookError, StorybookFrameRenderer, StorybookWindow};
#[derive(Debug)]
pub(crate) struct StorybookScrollFramePhaseTimes {
    pub(crate) apply: Duration,
    pub(crate) ensure_presented: Duration,
    pub(crate) redraw_band: Duration,
    pub(crate) update_presented: Duration,
    pub(crate) asset_defer: Duration,
    pub(crate) full_preview_redraw_fallback: bool,
}

impl StorybookWindow {
    pub(crate) fn render_wheel_scroll_cached_frame_phase_times_for_tests(
        &mut self,
        delta_y: f32,
        width: usize,
        height: usize,
        scale: f32,
    ) -> Result<StorybookScrollFramePhaseTimes, StorybookError> {
        let apply_started = Instant::now();
        self.apply_preview_scroll(delta_y, height);
        self.clear_document_hover_state();
        let apply = apply_started.elapsed();
        if !self.frame_cache_matches_scaled(width, height, scale) {
            self.frame_cache = Some(self.render_frame_cache_scaled(width, height, scale));
            if let Some(frame) = self.frame_cache.as_mut() {
                let ensure_started = Instant::now();
                frame.ensure_presented_frame(width, height);
                return Ok(StorybookScrollFramePhaseTimes {
                    apply,
                    ensure_presented: ensure_started.elapsed(),
                    redraw_band: Duration::ZERO,
                    update_presented: Duration::ZERO,
                    asset_defer: Duration::ZERO,
                    full_preview_redraw_fallback: true,
                });
            }
        }
        let Some(mut frame) = self.frame_cache.take() else {
            return Err("frame cache missing before phase-timed scroll render".into());
        };
        let request = self.frame_render_request(width, height);
        let rendered_scroll_y = frame.rendered_scroll_y();
        let ensure_started = Instant::now();
        frame.ensure_presented_frame(width, height);
        let ensure_presented = ensure_started.elapsed();
        let redraw_started = Instant::now();
        let scroll_redraw = StorybookFrameRenderer::redraw_preview_scroll_delta_with_result(
            frame.canvas_mut_preserving_presented(),
            &request,
            rendered_scroll_y,
        );
        let redraw_band = redraw_started.elapsed();
        let update_started = Instant::now();
        let can_scroll_redraw = scroll_redraw
            .is_some_and(|redraw| frame.update_presented_scroll_region(width, height, redraw));
        let update_presented = update_started.elapsed();
        let full_preview_redraw_fallback = scroll_redraw.is_none() || !can_scroll_redraw;
        if full_preview_redraw_fallback {
            frame.invalidate_presented();
            StorybookFrameRenderer::redraw_preview(frame.canvas_mut(), &request);
        }
        frame.set_rendered_scroll_y(self.scroll_y);
        self.frame_cache = Some(frame);
        let asset_started = Instant::now();
        self.start_deferred_asset_job_for_current_viewport(width, height);
        let asset_defer = asset_started.elapsed();
        Ok(StorybookScrollFramePhaseTimes {
            apply,
            ensure_presented,
            redraw_band,
            update_presented,
            asset_defer,
            full_preview_redraw_fallback,
        })
    }
}
