use super::*;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct DiffStats {
    pub(super) count: usize,
    pub(super) min_x: usize,
    pub(super) min_y: usize,
    pub(super) max_x: usize,
    pub(super) max_y: usize,
}

pub(super) fn source_diff_stats(
    left: &crate::canvas::Canvas,
    right: &crate::canvas::Canvas,
) -> DiffStats {
    let area = StorybookPreviewArea::for_window(FRAME_WIDTH, FRAME_HEIGHT, 0.0);
    let scale = left.scale_factor();
    let x = (area.x as f32 * scale).round() as usize;
    let y = (area.y as f32 * scale).round() as usize;
    let width = (area.width as f32 * scale).round() as usize;
    let height = (area.height as f32 * scale).round() as usize;
    diff_stats_in_rect(left, right, x, y, width, height)
}

pub(super) fn preview_diff_stats(
    left: &crate::canvas::Canvas,
    right: &crate::canvas::Canvas,
) -> DiffStats {
    let area = StorybookPreviewArea::for_window(FRAME_WIDTH, FRAME_HEIGHT, 0.0);
    diff_stats_in_rect(left, right, area.x, area.y, area.width, area.height)
}

pub(super) fn diff_stats_in_rect(
    left: &crate::canvas::Canvas,
    right: &crate::canvas::Canvas,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
) -> DiffStats {
    let mut stats = DiffStats {
        min_x: usize::MAX,
        min_y: usize::MAX,
        ..DiffStats::default()
    };
    left.pixels()
        .iter()
        .zip(right.pixels().iter())
        .enumerate()
        .for_each(|(index, (left_pixel, right_pixel))| {
            let pixel_x = index % left.width();
            let pixel_y = index / left.width();
            if pixel_x >= x
                && pixel_x < x + width
                && pixel_y >= y
                && pixel_y < y + height
                && left_pixel != right_pixel
            {
                stats.count += 1;
                stats.min_x = stats.min_x.min(pixel_x);
                stats.min_y = stats.min_y.min(pixel_y);
                stats.max_x = stats.max_x.max(pixel_x);
                stats.max_y = stats.max_y.max(pixel_y);
            }
        });
    if stats.count == 0 {
        return DiffStats::default();
    }
    stats
}
