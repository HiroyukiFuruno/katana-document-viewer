use super::*;

pub(super) fn assert_transparent_image_control_base(
    dark: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let scene = MediaControlFrameSupport::build_image_fixture_scene("direct/kdv-icon.png", dark)?;
    let canvas = MediaControlFrameSupport::render_image_fixture_scene_with_action_hover(
        "direct/kdv-icon.png",
        &scene,
        dark,
        None,
    );
    let hits = MediaControlFrameSupport::image_action_hits(&scene)?;
    let fill = color(&scene.theme, "selection")?;

    assert_eq!(
        6,
        hits.len(),
        "image fixture must expose every controller button"
    );
    for action_hit in hits {
        assert_transparent_hit(&canvas, &action_hit, fill, dark);
    }
    let hits = MediaControlFrameSupport::image_action_hits(&scene)?;
    assert_no_selection_fill_between_controls(&canvas, &hits, fill, dark);
    Ok(())
}

pub(super) fn assert_transparent_hit(
    canvas: &Canvas,
    action_hit: &MediaActionHit,
    fill: u32,
    dark: bool,
) {
    let filled = count_color_inside_control(canvas, &action_hit.hit, fill);
    let rect = &action_hit.hit.rect;
    assert_eq!(
        0, filled,
        "media control base must stay transparent and not use selection fill: dark={dark} action={} rect=({}, {}, {}, {})",
        action_hit.command, rect.x, rect.y, rect.width, rect.height
    );
}

pub(super) fn count_color_inside_control(
    canvas: &Canvas,
    hit: &UiTreeHostActionHit,
    color: u32,
) -> usize {
    let (left, top, right, bottom) = frame_rect_for_hit(hit);
    let left = left + 2;
    let top = top + 2;
    let right = right.saturating_sub(2);
    let bottom = bottom.saturating_sub(2);
    let mut count = 0usize;
    for y in top..bottom.min(canvas.height()) {
        for x in left..right.min(canvas.width()) {
            count += usize::from(canvas.pixels()[y * canvas.width() + x] == color);
        }
    }
    count
}

pub(super) fn assert_transparent_internal_hit(
    canvas: &Canvas,
    action_hit: &InternalControlHit,
    fill: u32,
    dark: bool,
) {
    let filled = count_color_inside_internal_control(canvas, action_hit, fill);
    assert_eq!(
        0, filled,
        "diagram internal control base must stay transparent and not use selection fill: dark={dark} action={} rect=({}, {}, {}, {})",
        action_hit.command, action_hit.left, action_hit.top, action_hit.right, action_hit.bottom
    );
}

pub(super) fn count_color_inside_internal_control(
    canvas: &Canvas,
    hit: &InternalControlHit,
    color: u32,
) -> usize {
    let left = hit.left + 2;
    let top = hit.top + 2;
    let right = hit.right.saturating_sub(2);
    let bottom = hit.bottom.saturating_sub(2);
    let mut count = 0usize;
    for y in top..bottom.min(canvas.height()) {
        for x in left..right.min(canvas.width()) {
            count += usize::from(canvas.pixels()[y * canvas.width() + x] == color);
        }
    }
    count
}
