use super::{FrameRenderRequest, PreviewScrollRedraw, StorybookFrameRenderer, preview_area};
use crate::canvas::{Canvas, SurfaceArea};
use crate::frame_status::StorybookFrameStatus;
use crate::layout::preview_status_y;
use crate::palette::StorybookPalette;
use crate::preview::PreviewScene;

const SCROLL_REDRAW_OVERSCAN: usize = 32;

impl StorybookFrameRenderer {
    #[cfg(test)]
    pub fn redraw_preview_scroll_delta(
        canvas: &mut Canvas,
        request: &FrameRenderRequest<'_>,
        previous_scroll_y: f32,
    ) -> bool {
        Self::redraw_preview_scroll_delta_with_result(canvas, request, previous_scroll_y).is_some()
    }

    pub fn redraw_preview_scroll_delta_with_result(
        canvas: &mut Canvas,
        request: &FrameRenderRequest<'_>,
        previous_scroll_y: f32,
    ) -> Option<PreviewScrollRedraw> {
        Self::redraw_preview_scroll_delta_with_mode(canvas, request, previous_scroll_y, true)
    }

    pub(crate) fn redraw_preview_scroll_delta_with_mode(
        canvas: &mut Canvas,
        request: &FrameRenderRequest<'_>,
        previous_scroll_y: f32,
        scroll_source_canvas: bool,
    ) -> Option<PreviewScrollRedraw> {
        if request.hovered_node_id.is_some()
            || request.hovered_action_node_id.is_some()
            || request.task_context_menu.is_some()
        {
            return None;
        }
        let scene = request.scene?;
        if scene.fullscreen_diagram_active() {
            return None;
        }
        if scene.mode != katana_document_viewer::ViewerMode::Document {
            return None;
        }
        let area = preview_area(request);
        let content_height = area.height;
        let previous = previous_scroll_y.round().max(0.0) as isize;
        let current = request.scroll_y.round().max(0.0) as isize;
        let delta = current.saturating_sub(previous);
        if delta == 0 {
            return Some(PreviewScrollRedraw {
                area_x: area.x,
                area_y: area.y,
                area_width: area.width,
                content_height,
                logical_delta_y: 0,
                band_y: 0,
                band_height: 0,
            });
        }
        if scene.needs_full_preview_redraw_for_scroll(
            previous_scroll_y,
            request.scroll_y,
            content_height,
        ) {
            return None;
        }
        if delta < 0 {
            return None;
        }
        let absolute_delta = delta.unsigned_abs();
        if absolute_delta == 0 || absolute_delta >= content_height {
            return None;
        }
        if scroll_source_canvas
            && !canvas.scroll_rect_vertically(area.x, area.y, area.width, content_height, -delta)
        {
            return None;
        }
        let palette = StorybookPalette::new(request.dark);
        let (band_y, band_height, band_scroll_y) = if delta > 0 {
            let default_band_y =
                content_height.saturating_sub(absolute_delta + SCROLL_REDRAW_OVERSCAN);
            let band_y = scene.scroll_redraw_band_y_for_downward_scroll(
                request.scroll_y,
                content_height,
                default_band_y,
            );
            (
                band_y,
                content_height.saturating_sub(band_y),
                request.scroll_y + band_y as f32,
            )
        } else {
            (0, absolute_delta, request.scroll_y)
        };
        canvas.fill_rect(
            area.x,
            area.y.saturating_add(band_y),
            area.width,
            band_height,
            palette.preview_background(),
        );
        Self::render_preview_content_direct(
            canvas,
            scene,
            SurfaceArea {
                x: area.x,
                y: area.y.saturating_add(band_y),
                width: area.width,
                height: area.height,
                scroll_y: band_scroll_y,
            },
            None,
            None,
            0,
        );
        Self::restore_below_preview_after_scroll_delta(canvas, request, scene, area, palette);
        Some(PreviewScrollRedraw {
            area_x: area.x,
            area_y: area.y,
            area_width: area.width,
            content_height,
            logical_delta_y: -delta,
            band_y,
            band_height,
        })
    }

    pub(crate) fn restore_below_preview_after_scroll_delta(
        canvas: &mut Canvas,
        request: &FrameRenderRequest<'_>,
        scene: &PreviewScene,
        area: SurfaceArea,
        palette: StorybookPalette,
    ) {
        let below_preview_y = area.y.saturating_add(area.height);
        if below_preview_y < request.height {
            canvas.fill_rect(
                area.x,
                below_preview_y,
                area.width,
                request.height.saturating_sub(below_preview_y),
                palette.background(),
            );
        }
        StorybookFrameStatus::draw(
            canvas,
            scene,
            area.x,
            preview_status_y(request.height),
            palette,
            request.last_command_label,
        );
    }
}
