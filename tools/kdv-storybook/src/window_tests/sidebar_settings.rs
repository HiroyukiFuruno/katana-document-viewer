use super::*;

#[test]
fn sidebar_theme_canvas_click_rebuilds_scene_as_light() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample.md"),
        PreviewBuilder::default(),
    );
    storybook.dark = true;
    storybook.update_scene(1000, 900)?;
    let (x, y) = settings_field_click_point(&storybook, StorybookSettingsField::Theme, 900)?;

    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(x, y, StorybookMouseButton::Left),
        1000,
        900,
    )?);
    storybook.update_scene(1000, 900)?;

    assert!(!storybook.dark);
    assert_eq!("katana-light", storybook_scene_theme_id(&storybook)?);
    Ok(())
}

#[test]
fn live_dark_toggle_point_clicks_dark_field_not_display_section()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample.md"),
        PreviewBuilder::default(),
    );
    storybook.dark = true;
    storybook.update_scene(1280, 900)?;
    let (x, y) = storybook.live_dark_toggle_point_for_acceptance(1280, 900)?;

    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(x, y, StorybookMouseButton::Left),
        1280,
        900,
    )?);

    assert!(!storybook.dark);
    assert!(!storybook.settings_state.is_collapsed("display"));
    storybook.update_scene(1280, 900)?;
    assert_eq!("katana-light", storybook_scene_theme_id(&storybook)?);
    Ok(())
}

#[test]
fn sidebar_settings_section_click_toggles_section_state() -> Result<(), Box<dyn std::error::Error>>
{
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample.md"),
        PreviewBuilder::default(),
    );

    assert!(storybook.apply_sidebar_hit(
        SidebarHitResult::SettingsAction(SettingsListAction::ToggleSection {
            section_id: "display".to_string(),
        }),
        1000,
        900,
    )?);

    assert!(storybook.settings_state.is_collapsed("display"));
    assert_eq!("toggle-settings-section", storybook.last_command_label);
    Ok(())
}

#[test]
fn sidebar_settings_section_canvas_click_toggles_section_state()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample.md"),
        PreviewBuilder::default(),
    );
    let (x, y) = settings_section_click_point(&storybook, "display", 900)?;

    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(x, y, StorybookMouseButton::Left),
        1000,
        900,
    )?);

    assert!(storybook.settings_state.is_collapsed("display"));
    assert_eq!("toggle-settings-section", storybook.last_command_label);
    Ok(())
}

#[test]
fn sidebar_settings_section_hover_marks_kuc_section_node() -> Result<(), Box<dyn std::error::Error>>
{
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample.md"),
        PreviewBuilder::default(),
    );
    let (x, y) = settings_section_click_point(&storybook, "display", 900)?;

    assert!(storybook.update_sidebar_settings_hover_for_canvas_point(x, y, 1000, 900));

    assert_eq!(
        Some(UiNodeId::new("settings-section:display")),
        storybook.settings_state.hovered_node_id()
    );
    Ok(())
}

#[test]
fn hover_setting_does_not_invalidate_preview_scene() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample.md"),
        PreviewBuilder::default(),
    );
    storybook.update_scene(1000, 900)?;
    storybook.hovered_node_id = Some("node-1".to_string());

    assert!(storybook.apply_settings_field(StorybookSettingsField::Hover, 1000, 900)?);

    assert!(storybook.scene.is_some());
    assert!(storybook.hovered_node_id.is_none());
    assert!(!storybook.scene_refresh_needed(false));
    Ok(())
}
