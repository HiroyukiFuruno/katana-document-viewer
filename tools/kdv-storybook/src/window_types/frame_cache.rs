use crate::canvas::Canvas;
use crate::frame::PreviewScrollRedraw;
use katana_ui_core_storybook::StorybookPresentation;

#[derive(Debug, Clone, PartialEq)]
pub(in crate::window) struct StorybookFrameCache {
    pub(in crate::window) width: usize,
    pub(in crate::window) height: usize,
    rendered_scroll_y: f32,
    canvas: Canvas,
    presented: Option<Canvas>,
}

impl StorybookFrameCache {
    pub(in crate::window) fn new(canvas: Canvas) -> Self {
        Self::new_for_scroll(canvas, 0.0)
    }

    pub(in crate::window) fn new_for_scroll(canvas: Canvas, rendered_scroll_y: f32) -> Self {
        let width = canvas.logical_width();
        let height = canvas.logical_height();
        Self {
            width,
            height,
            rendered_scroll_y,
            canvas,
            presented: None,
        }
    }

    pub(in crate::window) fn matches(&self, width: usize, height: usize) -> bool {
        self.width == width && self.height == height
    }

    pub(in crate::window) fn matches_scaled(
        &self,
        width: usize,
        height: usize,
        scale: f32,
    ) -> bool {
        self.matches(width, height) && (self.canvas.scale_factor() - scale).abs() < f32::EPSILON
    }

    pub(in crate::window) fn pixels(&self) -> &[u32] {
        self.canvas.pixels()
    }

    pub(in crate::window) fn canvas(&self) -> &Canvas {
        &self.canvas
    }

    pub(in crate::window) fn canvas_mut(&mut self) -> &mut Canvas {
        self.presented = None;
        &mut self.canvas
    }

    pub(in crate::window) fn canvas_mut_preserving_presented(&mut self) -> &mut Canvas {
        &mut self.canvas
    }

    pub(in crate::window) fn invalidate_presented(&mut self) {
        self.presented = None;
    }

    pub(in crate::window) fn ensure_presented_frame(&mut self, width: usize, height: usize) {
        let _ = self.presented_frame(width, height);
    }

    pub(in crate::window) fn update_presented_scroll_region(
        &mut self,
        width: usize,
        height: usize,
        redraw: PreviewScrollRedraw,
    ) -> bool {
        self.ensure_presented_frame(width, height);
        let Some(presented) = self.presented.as_mut() else {
            return false;
        };
        let full_band_redraw = redraw.content_height > 0
            && redraw.band_y == 0
            && redraw.band_height == redraw.content_height;
        if !full_band_redraw {
            if !presented.scroll_rect_vertically(
                redraw.area_x,
                redraw.area_y,
                redraw.area_width,
                redraw.content_height,
                redraw.logical_delta_y,
            ) {
                return false;
            }
            if redraw.band_height == 0 {
                return true;
            }
        }
        let source = &self.canvas;
        StorybookPresentation::present_frame_region_for_window_into(
            source,
            presented,
            redraw.area_x,
            redraw.area_y.saturating_add(redraw.band_y),
            redraw.area_width,
            redraw.band_height,
        )
    }

    pub(in crate::window) fn presented_frame(&mut self, width: usize, height: usize) -> &Canvas {
        if !self.presented.as_ref().is_some_and(|canvas| {
            canvas.logical_width() == width && canvas.logical_height() == height
        }) {
            let fill = self.pixels().first().copied().unwrap_or_default();
            let mut target = self
                .presented
                .take()
                .unwrap_or_else(|| Canvas::new(width.max(1), height.max(1), fill));
            StorybookPresentation::present_frame_for_window_into(
                self.canvas(),
                &mut target,
                width,
                height,
                fill,
            );
            self.presented = Some(target);
        }
        match self.presented.as_ref() {
            Some(presented) => presented,
            None => self.canvas(),
        }
    }

    pub(in crate::window) fn rendered_scroll_y(&self) -> f32 {
        self.rendered_scroll_y
    }

    pub(in crate::window) fn set_rendered_scroll_y(&mut self, value: f32) {
        self.rendered_scroll_y = value;
    }
}
