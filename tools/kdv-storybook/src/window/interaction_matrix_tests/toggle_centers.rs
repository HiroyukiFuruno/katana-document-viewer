use super::*;

#[test]
fn storybook_window_file_tree_hover_draws_kuc_row_background()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_catalog()?;
    let file_id = storybook.catalog.fixtures[1].label.clone();
    let (file_x, file_y) = file_tree_item_point(&storybook, &file_id)?;

    let normal = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert!(storybook.update_sidebar_tree_hover_for_canvas_point(
        file_x,
        file_y,
        WINDOW_WIDTH,
        WINDOW_HEIGHT
    ));
    let hovered = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);

    let normal_count = color_count(&normal, SIDEBAR_TREE_HOVER_BACKGROUND);
    let hovered_count = color_count(&hovered, SIDEBAR_TREE_HOVER_BACKGROUND);
    assert!(
        hovered_count > normal_count,
        "window file tree hover must paint KUC row hover background: normal={normal_count} hovered={hovered_count}"
    );
    Ok(())
}

#[test]
fn storybook_window_settings_toggle_hover_draws_kuc_preset_border()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_minimal_catalog();
    let (dark_x, dark_y) = settings_field_point(&storybook, StorybookSettingsField::Dark)?;

    let normal = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert!(
        storybook.asset_job.is_none(),
        "settings hover render must not start preview asset work"
    );
    assert!(storybook.update_sidebar_settings_hover_for_canvas_point(
        dark_x,
        dark_y,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    ));
    let hovered = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert!(
        storybook.asset_job.is_none(),
        "settings hover repaint must stay inside the KUC sidebar layer"
    );

    let normal_count = color_count(&normal, KUC_DARK_HOVER_BORDER);
    let hovered_count = color_count(&hovered, KUC_DARK_HOVER_BORDER);
    assert!(
        hovered_count > normal_count,
        "window settings toggle hover must paint KUC interactive preset border: normal={normal_count} hovered={hovered_count}"
    );
    Ok(())
}

#[test]
fn storybook_window_settings_toggle_click_uses_kuc_action_target_center()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_catalog()?;
    storybook.update_scene(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let (dark_x, dark_y) = settings_field_point(&storybook, StorybookSettingsField::Dark)?;
    let pointer = StorybookPointer::new(dark_x, dark_y, StorybookMouseButton::Left);

    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(pointer.x, pointer.y, WINDOW_WIDTH, WINDOW_HEIGHT),
        "rendered KUC settings row center must be the SettingsList pointer lane"
    );
    assert!(storybook.apply_canvas_click(pointer, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    assert!(
        !storybook.dark,
        "clicking the rendered KUC settings row center must toggle the dark setting"
    );
    Ok(())
}

#[test]
fn storybook_window_interaction_toggles_click_use_kuc_action_target_center()
-> Result<(), Box<dyn std::error::Error>> {
    let cases = [
        (
            StorybookSettingsField::Hover,
            is_hover_highlight_enabled as fn(&super::super::StorybookWindow) -> bool,
        ),
        (
            StorybookSettingsField::Selection,
            is_selection_enabled as fn(&super::super::StorybookWindow) -> bool,
        ),
        (
            StorybookSettingsField::ImageControls,
            is_image_controls_enabled as fn(&super::super::StorybookWindow) -> bool,
        ),
        (
            StorybookSettingsField::DiagramControls,
            is_diagram_controls_enabled as fn(&super::super::StorybookWindow) -> bool,
        ),
        (
            StorybookSettingsField::CodeControls,
            is_code_controls_enabled as fn(&super::super::StorybookWindow) -> bool,
        ),
    ];

    for (field, is_enabled) in cases {
        let mut storybook = storybook_with_catalog()?;
        storybook.update_scene(WINDOW_WIDTH, WINDOW_HEIGHT)?;
        let (x, y) = settings_field_point(&storybook, field)?;
        let pointer = StorybookPointer::new(x, y, StorybookMouseButton::Left);

        assert_eq!(
            UiCursor::Pointer,
            storybook.cursor_for_canvas_point(pointer.x, pointer.y, WINDOW_WIDTH, WINDOW_HEIGHT),
            "rendered KUC settings row center must be clickable: {field:?}"
        );
        assert!(storybook.apply_canvas_click(pointer, WINDOW_WIDTH, WINDOW_HEIGHT)?);
        assert!(
            !is_enabled(&storybook),
            "clicking rendered KUC settings row center must toggle off: {field:?}"
        );
    }
    Ok(())
}
