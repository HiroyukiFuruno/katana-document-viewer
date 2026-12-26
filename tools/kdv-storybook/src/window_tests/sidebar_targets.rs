use super::*;

pub(super) fn settings_field_click_point(
    storybook: &StorybookWindow,
    field: StorybookSettingsField,
    height: usize,
) -> Result<(f32, f32), Box<dyn std::error::Error>> {
    let point = StorybookSidebar::settings_field_canvas_point(StorybookSettingsFieldHitRequest {
        scene: storybook.scene.as_ref(),
        dark: storybook.dark,
        interaction: &storybook.interaction,
        typography: storybook.typography,
        settings_state: &storybook.settings_state,
        width: sidebar_content_width(),
        height: sidebar_content_height(height),
        scroll: storybook.sidebar_scroll,
        field_id: field.id(),
    })
    .ok_or_else(|| format!("settings field hit not found: {field:?}"))?;

    Ok((point.x, point.y))
}

pub(super) fn settings_section_click_point(
    storybook: &StorybookWindow,
    section_id: &str,
    height: usize,
) -> Result<(f32, f32), Box<dyn std::error::Error>> {
    let point =
        StorybookSidebar::settings_section_canvas_point(StorybookSettingsSectionHitRequest {
            scene: storybook.scene.as_ref(),
            dark: storybook.dark,
            interaction: &storybook.interaction,
            typography: storybook.typography,
            settings_state: &storybook.settings_state,
            width: sidebar_content_width(),
            height: sidebar_content_height(height),
            scroll: storybook.sidebar_scroll,
            section_id,
        })
        .ok_or_else(|| format!("settings section hit not found: {section_id}"))?;

    Ok((point.x, point.y))
}

pub(super) fn tree_directory_click_point(
    storybook: &StorybookWindow,
    directory_id: &str,
    height: usize,
) -> Result<(f32, f32), Box<dyn std::error::Error>> {
    tree_item_canvas_point(storybook, directory_id, height)
}

pub(super) fn tree_fixture_click_point(
    storybook: &StorybookWindow,
    fixture_index: usize,
    height: usize,
) -> Result<(f32, f32), Box<dyn std::error::Error>> {
    let expected = &storybook.catalog.fixtures[fixture_index].label;
    tree_item_canvas_point(storybook, expected, height)
}

pub(super) fn tree_item_canvas_point(
    storybook: &StorybookWindow,
    item_id: &str,
    height: usize,
) -> Result<(f32, f32), Box<dyn std::error::Error>> {
    let point =
        StorybookSidebar::fixture_canvas_point_for_item_id(StorybookFileTreeItemPointRequest {
            fixtures: &storybook.catalog.fixtures,
            selected_index: storybook.selected_index,
            state: &storybook.file_tree_state,
            item_id,
            height: sidebar_content_height(height),
            scroll: storybook.sidebar_scroll,
        })
        .ok_or_else(|| format!("tree item hit not found: {item_id}"))?;
    Ok((point.x, point.y))
}
