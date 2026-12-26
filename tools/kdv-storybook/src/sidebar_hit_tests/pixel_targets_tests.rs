use super::*;

pub(super) fn rendered_settings_host_action_canvas_point(
    fixtures: &[StorybookFixture],
    interaction: &ViewerInteractionConfig,
    height: usize,
    field_id: &str,
) -> (f32, f32) {
    let content_height = sidebar_content_height(height);
    let content_width = sidebar_content_width();
    let settings_list = StorybookSidebar::settings_list_for_hit_contract(
        crate::sidebar::SettingsListHitContractRequest {
            scene: None,
            dark: true,
            interaction,
            typography: ViewerTypographyConfig::default(),
            settings_state: &Default::default(),
            preview_width: content_width,
            preview_height: content_height,
        },
    );
    rendered_host_action_canvas_point(fixtures, interaction, height, |plan| {
        matches!(
            settings_list.action_from_host_plan(plan),
            Some(SettingsListAction::UpdateField {
                field_id: ref candidate,
                ..
            }) if candidate == field_id
        )
    })
}

pub(super) fn rendered_file_row_canvas_point_at_scale(
    fixtures: &[StorybookFixture],
    interaction: &ViewerInteractionConfig,
    height: usize,
    scale: f32,
) -> (f32, f32) {
    let canvas = rendered_sidebar_canvas(fixtures, interaction, height, scale);
    let Some((local_x, local_y)) = rendered_file_row_center(&canvas) else {
        return missing_canvas_point("rendered KUC selected file row not found".to_string());
    };
    (
        sidebar_content_x() as f32 + local_x,
        SIDEBAR_CONTENT_INSET as f32 + local_y,
    )
}

pub(super) fn rendered_file_row_center(canvas: &Canvas) -> Option<(f32, f32)> {
    let top_y = first_file_row_selection_row(canvas)?;
    let bottom_y = top_y
        .saturating_add((24.0 * canvas.scale_factor()) as usize)
        .min(canvas.height());
    let (min_x, min_y, max_x, max_y) = color_bounds(canvas, DARK_SELECTION, top_y, bottom_y)?;
    Some((
        (min_x + max_x) as f32 / 2.0 / canvas.scale_factor(),
        (min_y + max_y) as f32 / 2.0 / canvas.scale_factor(),
    ))
}

pub(super) fn first_file_row_selection_row(canvas: &Canvas) -> Option<usize> {
    let max_y = canvas.height() / 2;
    (0..max_y).find(|y| {
        let selection_pixels = (0..canvas.width())
            .filter(|x| physical_pixel(canvas, *x, *y) == DARK_SELECTION)
            .count();
        selection_pixels >= MIN_FILE_ROW_SELECTION_PIXELS_PER_ROW
    })
}

pub(super) fn rendered_toggle_track_center(canvas: &Canvas) -> Option<(f32, f32)> {
    let top_y = first_toggle_track_row(canvas)?;
    let bottom_y = top_y
        .saturating_add((22.0 * canvas.scale_factor()) as usize)
        .min(canvas.height());
    let (min_x, min_y, max_x, max_y) = color_bounds(canvas, DARK_ACCENT, top_y, bottom_y)?;
    Some((
        (min_x + max_x) as f32 / 2.0 / canvas.scale_factor(),
        (min_y + max_y) as f32 / 2.0 / canvas.scale_factor(),
    ))
}

pub(super) fn color_bounds(
    canvas: &Canvas,
    color: u32,
    top_y: usize,
    bottom_y: usize,
) -> Option<(usize, usize, usize, usize)> {
    let mut min_x = usize::MAX;
    let mut min_y = usize::MAX;
    let mut max_x = 0usize;
    let mut max_y = 0usize;
    let mut found = false;
    for y in top_y..bottom_y {
        for x in 0..canvas.width() {
            if physical_pixel(canvas, x, y) != color {
                continue;
            }
            found = true;
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
    }
    found.then_some((min_x, min_y, max_x, max_y))
}

pub(super) fn first_toggle_track_row(canvas: &Canvas) -> Option<usize> {
    let min_y = canvas.height() / 3;
    (min_y..canvas.height()).find(|y| {
        let accent_pixels = (0..canvas.width())
            .filter(|x| physical_pixel(canvas, *x, *y) == DARK_ACCENT)
            .count();
        accent_pixels >= MIN_TOGGLE_TRACK_PIXELS_PER_ROW
    })
}

pub(super) fn physical_pixel(canvas: &Canvas, x: usize, y: usize) -> u32 {
    canvas.pixels()[y * canvas.width() + x]
}
