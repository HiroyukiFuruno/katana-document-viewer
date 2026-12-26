use super::*;

#[test]
fn storybook_window_selection_highlight_changes_viewer_pixels()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample_basic.md"),
        PreviewBuilder::default(),
    );
    let width = 1000;
    let height = 900;
    storybook.update_frame_size(width, height);
    storybook.update_scene(width, height)?;
    let base = storybook.render_canvas(width, height);
    storybook.set_text_selection_for_tests((0, 0), (width, height));

    let selected = storybook.render_canvas(width, height);

    assert!(pixel_diff_count(&base, &selected) > 0);
    Ok(())
}

#[test]
fn storybook_window_selection_setting_disables_selection_copy()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample_basic.md"),
        PreviewBuilder::default(),
    );
    let width = 1000;
    let height = 900;
    storybook.update_frame_size(width, height);
    storybook.update_scene(width, height)?;
    storybook.interaction.selection_enabled = false;
    storybook.set_text_selection_for_tests((0, 0), (width, height));

    assert_eq!(
        None,
        storybook.selected_text_payload_for_tests(width, height)
    );
    Ok(())
}
