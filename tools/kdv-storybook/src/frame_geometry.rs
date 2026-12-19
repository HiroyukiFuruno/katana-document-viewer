use super::FrameRenderRequest;
use crate::canvas::SurfaceArea;
use crate::layout::StorybookPreviewArea;

pub(crate) fn preview_area(request: &FrameRenderRequest<'_>) -> SurfaceArea {
    let area = StorybookPreviewArea::for_window(request.width, request.height, request.scroll_y);
    SurfaceArea {
        x: area.x,
        y: area.y,
        width: area.width,
        height: area.height,
        scroll_y: area.scroll_y,
    }
}

pub(crate) fn fullscreen_area(request: &FrameRenderRequest<'_>) -> SurfaceArea {
    SurfaceArea {
        x: 0,
        y: 0,
        width: request.width,
        height: request.height,
        scroll_y: 0.0,
    }
}
