use super::*;

pub(super) fn assert_no_selection_fill_between_controls(
    canvas: &Canvas,
    hits: &[MediaActionHit],
    fill: u32,
    dark: bool,
) {
    let mut rows = hits.iter().collect::<Vec<_>>();
    rows.sort_by_key(|hit| (hit.hit.rect.y, hit.hit.rect.x));
    for pair in rows.windows(2) {
        let left = pair[0];
        let right = pair[1];
        if left.hit.rect.y != right.hit.rect.y {
            continue;
        }
        let filled = count_color_between_controls(canvas, &left.hit, &right.hit, fill);
        assert_eq!(
            0, filled,
            "media control row gap must stay transparent: dark={dark} left={} right={}",
            left.command, right.command
        );
    }
}

pub(super) fn count_color_between_controls(
    canvas: &Canvas,
    left: &UiTreeHostActionHit,
    right: &UiTreeHostActionHit,
    color: u32,
) -> usize {
    let (_, top, left_edge, bottom) = frame_rect_for_hit(left);
    let (right_edge, _, _, _) = frame_rect_for_hit(right);
    if left_edge >= right_edge {
        return 0;
    }
    let mut count = 0usize;
    for y in top..bottom.min(canvas.height()) {
        for x in left_edge..right_edge.min(canvas.width()) {
            count += usize::from(canvas.pixels()[y * canvas.width() + x] == color);
        }
    }
    count
}

pub(super) fn assert_no_selection_fill_between_internal_controls(
    canvas: &Canvas,
    hits: &[InternalControlHit],
    fill: u32,
    dark: bool,
) {
    let mut rows = hits.iter().collect::<Vec<_>>();
    rows.sort_by_key(|hit| (hit.top, hit.left));
    for pair in rows.windows(2) {
        let left = pair[0];
        let right = pair[1];
        if left.top != right.top {
            continue;
        }
        let filled = count_color_between_internal_controls(canvas, left, right, fill);
        assert_eq!(
            0, filled,
            "diagram internal control row gap must stay transparent: dark={dark} left={} right={}",
            left.command, right.command
        );
    }
}

pub(super) fn count_color_between_internal_controls(
    canvas: &Canvas,
    left: &InternalControlHit,
    right: &InternalControlHit,
    color: u32,
) -> usize {
    if left.right >= right.left {
        return 0;
    }
    let mut count = 0usize;
    for y in left.top..left.bottom.min(canvas.height()) {
        for x in left.right..right.left.min(canvas.width()) {
            count += usize::from(canvas.pixels()[y * canvas.width() + x] == color);
        }
    }
    count
}
