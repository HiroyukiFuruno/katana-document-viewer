use super::*;

#[test]
fn table_hover_after_presented_scroll_matches_full_redraw() -> Result<(), Box<dyn std::error::Error>>
{
    let mut storybook = sample_window();
    storybook.update_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    let table_y = table_target_y(&storybook)?;
    let start_scroll = table_start_scroll(&storybook, FRAME_HEIGHT)?;
    storybook.scroll_y_for_tests(start_scroll);
    storybook.render_cached_scroll_canvas_scaled_for_tests(FRAME_WIDTH, FRAME_HEIGHT, 2.0)?;
    storybook.render_wheel_scroll_presented_frame_for_tests(
        -1.0,
        FRAME_WIDTH,
        FRAME_HEIGHT,
        2.0,
    )?;

    let target_scroll = start_scroll + 48.0;
    let hover = table_hover_point(table_y, target_scroll);
    assert!(
        storybook.update_document_hover_for_canvas_point(
            hover.0,
            hover.1,
            FRAME_WIDTH,
            FRAME_HEIGHT
        ),
        "hovering the table after presented-scroll must resolve through KUC hits"
    );
    storybook.render_cached_scroll_presented_frame_for_tests(FRAME_WIDTH, FRAME_HEIGHT, 2.0)?;
    let cached_hover = storybook.present_cached_frame_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;

    let mut reference = sample_window();
    reference.update_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    reference.scroll_y_for_tests(target_scroll);
    assert!(
        reference.update_document_hover_for_canvas_point(
            hover.0,
            hover.1,
            FRAME_WIDTH,
            FRAME_HEIGHT
        ),
        "hovering the table on a full redraw reference must resolve through KUC hits"
    );
    reference.render_cached_scroll_canvas_scaled_for_tests(FRAME_WIDTH, FRAME_HEIGHT, 2.0)?;
    let full_hover = reference.present_cached_frame_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;

    assert_eq!(
        DiffStats::default(),
        preview_diff_stats(&cached_hover, &full_hover),
        "table hover after cached presented-scroll must not change layout compared with full redraw"
    );
    Ok(())
}

#[test]
fn table_target_height_does_not_overlap_following_viewer_node()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = sample_window();
    storybook.update_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    let scene = storybook.scene_for_tests().ok_or("scene missing")?;
    let table = table_target(scene)?;
    let table_bottom = table.rect.y + table.rect.height;
    let next = scene
        .targets
        .iter()
        .filter(|target| target.rect.y > table.rect.y + 1.0)
        .min_by(|left, right| {
            left.rect
                .y
                .partial_cmp(&right.rect.y)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .ok_or("following table target missing")?;

    assert!(
        next.rect.y + 0.5 >= table_bottom,
        "table planned rect must reserve enough height for wrapped cells: table={:?} next={:?}",
        table.rect,
        next.rect
    );
    Ok(())
}
