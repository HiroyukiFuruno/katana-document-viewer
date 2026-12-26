pub(super) fn pixel_diff_count(
    left: &crate::canvas::Canvas,
    right: &crate::canvas::Canvas,
) -> usize {
    left.pixels()
        .iter()
        .zip(right.pixels().iter())
        .filter(|(left, right)| left != right)
        .count()
}

pub(super) fn pixel_diff_count_in_rect(
    left: &crate::canvas::Canvas,
    right: &crate::canvas::Canvas,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
) -> usize {
    let max_x = x.saturating_add(width).min(left.width());
    let max_y = y.saturating_add(height).min(left.height());
    let mut diff = 0;
    for y in y..max_y {
        for x in x..max_x {
            let index = y * left.width() + x;
            if left.pixels()[index] != right.pixels()[index] {
                diff += 1;
            }
        }
    }
    diff
}

pub(super) fn pixel_diff_count_in_radius(
    left: &crate::canvas::Canvas,
    right: &crate::canvas::Canvas,
    center_x: usize,
    center_y: usize,
    radius: usize,
) -> usize {
    let width = left.width();
    let height = left.height();
    let min_x = center_x.saturating_sub(radius);
    let min_y = center_y.saturating_sub(radius);
    let max_x = (center_x.saturating_add(radius)).min(width.saturating_sub(1));
    let max_y = (center_y.saturating_add(radius)).min(height.saturating_sub(1));

    let mut diff = 0;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let index = y * width + x;
            if left.pixels()[index] != right.pixels()[index] {
                diff += 1;
            }
        }
    }
    diff
}
