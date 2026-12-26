use super::*;

#[test]
fn storybook_window_settings_toggle_click_uses_kuc_action_target_edges()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_catalog()?;
    storybook.update_scene(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let target = settings_field_target(&storybook, StorybookSettingsField::Dark)?;
    let half_width = target.center_x - target.left;
    let y = SIDEBAR_CONTENT_INSET as f32 + target.center_y;
    let left = sidebar_content_x() as f32 + target.left + 1.0;
    let right = sidebar_content_x() as f32 + target.center_x + half_width - 1.0;

    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(left, y, WINDOW_WIDTH, WINDOW_HEIGHT),
        "rendered KUC settings row left edge must be clickable"
    );
    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(left, y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )?);
    assert!(!storybook.dark);

    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(right, y, WINDOW_WIDTH, WINDOW_HEIGHT),
        "rendered KUC settings row right edge must be clickable"
    );
    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(right, y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )?);
    assert!(storybook.dark);
    Ok(())
}

#[test]
fn storybook_window_settings_toggle_edge_hover_and_click_use_kuc_action_target()
-> Result<(), Box<dyn std::error::Error>> {
    for edge in [ToggleEdge::Left, ToggleEdge::Right] {
        let mut storybook = storybook_with_catalog()?;
        storybook.update_scene(WINDOW_WIDTH, WINDOW_HEIGHT)?;
        let (x, y) = settings_toggle_edge_point(&storybook, edge)?;

        let normal = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
        assert!(storybook.update_sidebar_settings_hover_for_canvas_point(
            x,
            y,
            WINDOW_WIDTH,
            WINDOW_HEIGHT
        ));
        assert_eq!(
            UiCursor::Pointer,
            storybook.cursor_for_canvas_point(x, y, WINDOW_WIDTH, WINDOW_HEIGHT),
            "rendered KUC settings row {edge:?} edge must expose pointer cursor"
        );
        let hovered = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
        let normal_count = color_count(&normal, KUC_DARK_HOVER_BORDER);
        let hovered_count = color_count(&hovered, KUC_DARK_HOVER_BORDER);
        assert!(
            hovered_count > normal_count,
            "rendered KUC settings row {edge:?} edge hover must paint preset border: normal={normal_count} hovered={hovered_count}"
        );

        assert!(storybook.apply_canvas_click(
            StorybookPointer::new(x, y, StorybookMouseButton::Left),
            WINDOW_WIDTH,
            WINDOW_HEIGHT,
        )?);
        assert!(
            !storybook.dark,
            "clicking the rendered KUC settings row {edge:?} edge must toggle the dark setting"
        );
    }
    Ok(())
}
