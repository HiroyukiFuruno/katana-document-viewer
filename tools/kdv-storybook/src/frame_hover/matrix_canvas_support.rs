use crate::canvas::Canvas;
use crate::layout::{HEADER_HEIGHT, SIDEBAR_WIDTH};
use crate::preview::PreviewScene;
use katana_ui_core_storybook::UiTreeNodeHit;
use std::collections::BTreeMap;

pub(super) fn scene_target_preview_bounds(
    scene: &PreviewScene,
    target: &UiTreeNodeHit,
    scroll_y: f32,
    canvas: &Canvas,
) -> (usize, usize, usize, usize) {
    let Some(scene_target) = scene.target_for_node_id(target.node_id.as_str()) else {
        return node_hit_block_row_preview_bounds(target, scroll_y, canvas);
    };
    let preview_left = SIDEBAR_WIDTH + 16;
    let preview_top = HEADER_HEIGHT + 16;
    let preview_right = canvas.width().saturating_sub(16);
    let preview_bottom = canvas.height().saturating_sub(16);
    let top = preview_top + ((scene_target.rect.y - scroll_y).round().max(0.0) as usize);
    let height = scene_target.rect.height.round().max(1.0) as usize;
    (
        preview_left.min(preview_right),
        top.min(preview_bottom),
        preview_right.saturating_sub(preview_left),
        height.min(preview_bottom.saturating_sub(top)),
    )
}

pub(super) fn node_hit_block_row_preview_bounds(
    target: &UiTreeNodeHit,
    scroll_y: f32,
    canvas: &Canvas,
) -> (usize, usize, usize, usize) {
    let preview_left = SIDEBAR_WIDTH + 16;
    let preview_top = HEADER_HEIGHT + 16;
    let preview_right = canvas.width().saturating_sub(16);
    let preview_bottom = canvas.height().saturating_sub(16);
    let target_y = target.rect.y as f32;
    let top = preview_top + ((target_y - scroll_y).round().max(0.0) as usize);
    let width = preview_right.saturating_sub(preview_left);
    let height = target.rect.height.max(1);
    (
        preview_left.min(preview_right),
        top.min(preview_bottom),
        width.min(preview_right.saturating_sub(preview_left)),
        height.min(preview_bottom.saturating_sub(top)),
    )
}

pub(super) fn preview_hover_diff_by_expected_rect(
    left: &Canvas,
    right: &Canvas,
    bounds: (usize, usize, usize, usize),
) -> (usize, usize) {
    let (left_offset, top_offset, width_offset, height_offset) = bounds;
    let preview_left = SIDEBAR_WIDTH + 16;
    let preview_top = HEADER_HEIGHT + 16;
    let preview_right = left.width().saturating_sub(16);
    let preview_bottom = left.height().saturating_sub(16);
    let mut inside = 0usize;
    let mut outside = 0usize;
    for (index, (left_pixel, right_pixel)) in
        left.pixels().iter().zip(right.pixels().iter()).enumerate()
    {
        let x = index % left.width();
        let y = index / left.width();
        if x < preview_left || x >= preview_right || y < preview_top || y >= preview_bottom {
            continue;
        }
        if left_pixel == right_pixel {
            continue;
        }
        if inside_bounds(x, y, left_offset, top_offset, width_offset, height_offset) {
            inside += 1;
        } else {
            outside += 1;
        }
    }
    (inside, outside)
}

pub(super) fn preview_diff_bounds(
    left: &Canvas,
    right: &Canvas,
) -> Option<(usize, usize, usize, usize)> {
    let mut min_x = left.width();
    let mut min_y = left.height();
    let mut max_x = 0usize;
    let mut max_y = 0usize;
    let mut found = false;
    for (index, (left_pixel, right_pixel)) in
        left.pixels().iter().zip(right.pixels().iter()).enumerate()
    {
        if left_pixel == right_pixel {
            continue;
        }
        let x = index % left.width();
        let y = index / left.width();
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
        found = true;
    }
    found.then_some((min_x, min_y, max_x, max_y))
}

pub(super) fn foreground_ink_retention_ratio(
    normal: &Canvas,
    hovered: &Canvas,
    bounds: (usize, usize, usize, usize),
) -> usize {
    let normal_ink = foreground_ink_count(normal, bounds);
    let hovered_ink = foreground_ink_count(hovered, bounds);
    if normal_ink == 0 {
        return 0;
    }
    hovered_ink.saturating_mul(100) / normal_ink
}

fn foreground_ink_count(canvas: &Canvas, bounds: (usize, usize, usize, usize)) -> usize {
    let (left, top, width, height) = bounds;
    let background = dominant_color(canvas, bounds);
    let mut foreground = 0usize;
    for y in top..top.saturating_add(height).min(canvas.height()) {
        for x in left..left.saturating_add(width).min(canvas.width()) {
            let index = y * canvas.width() + x;
            if canvas.pixels()[index] != background {
                foreground = foreground.saturating_add(1);
            }
        }
    }
    foreground
}

fn dominant_color(canvas: &Canvas, bounds: (usize, usize, usize, usize)) -> u32 {
    let (left, top, width, height) = bounds;
    let mut counts = BTreeMap::<u32, usize>::new();
    for y in top..top.saturating_add(height).min(canvas.height()) {
        for x in left..left.saturating_add(width).min(canvas.width()) {
            let color = canvas.pixels()[y * canvas.width() + x];
            let count = counts.entry(color).or_default();
            *count = count.saturating_add(1);
        }
    }
    counts
        .into_iter()
        .max_by_key(|(_, count)| *count)
        .map(|(color, _)| color)
        .unwrap_or(0)
}

fn inside_bounds(x: usize, y: usize, left: usize, top: usize, width: usize, height: usize) -> bool {
    x >= left && x < left.saturating_add(width) && y >= top && y < top.saturating_add(height)
}
