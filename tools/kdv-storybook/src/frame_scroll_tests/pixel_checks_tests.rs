use super::*;

pub(super) fn preview_diff_pixel_count(left: &Canvas, right: &Canvas) -> usize {
    left.pixels()
        .iter()
        .zip(right.pixels().iter())
        .enumerate()
        .filter(|(index, (left_pixel, right_pixel))| {
            inside_preview(*index, left.width()) && left_pixel != right_pixel
        })
        .count()
}

pub(super) fn tail_background_ratio(canvas: &Canvas, theme_background: u32) -> usize {
    let mut background = 0;
    let mut total = 0;
    let area = StorybookPreviewArea::for_window(canvas.width(), canvas.height(), 0.0);
    let start_y = area.y + area.height / 2;
    let end_y = area.y + area.height;
    for y in start_y..end_y {
        for x in area.x..area.x + area.width {
            total += 1;
            if is_blank_tail_pixel(canvas.pixels()[y * canvas.width() + x], theme_background) {
                background += 1;
            }
        }
    }
    if total == 0 {
        return 0;
    }
    background * 100 / total
}

pub(super) fn is_blank_tail_pixel(pixel: u32, theme_background: u32) -> bool {
    pixel == PREVIEW_BACKGROUND || pixel == theme_background
}

pub(super) fn dark_theme_rgb(name: &str) -> Result<u32, Box<dyn std::error::Error>> {
    let theme = KucThemeBridge::from_kdv(&KdvThemeSnapshot::katana_dark())?;
    let rgba = theme
        .color(name)
        .ok_or_else(|| format!("missing KUC theme color token: {name}"))?;
    Ok(((rgba[0] as u32) << 16) | ((rgba[1] as u32) << 8) | rgba[2] as u32)
}

pub(super) fn assert_shell_unchanged(shell: &Canvas, actual: &Canvas) {
    for (index, (shell_pixel, actual_pixel)) in shell
        .pixels()
        .iter()
        .zip(actual.pixels().iter())
        .enumerate()
    {
        if inside_preview(index, shell.width()) {
            continue;
        }
        assert_eq!(
            shell_pixel, actual_pixel,
            "preview rendering changed shell pixel index {index}"
        );
    }
}

pub(super) fn inside_preview(index: usize, width: usize) -> bool {
    let x = index % width;
    let y = index / width;
    let area = StorybookPreviewArea::for_window(width, COMPACT_FRAME_HEIGHT, 0.0);
    x >= area.x && y >= area.y
}

pub(super) fn preview_height(frame_height: usize) -> f32 {
    StorybookPreviewArea::for_window(FRAME_WIDTH, frame_height, 0.0).height as f32
}
