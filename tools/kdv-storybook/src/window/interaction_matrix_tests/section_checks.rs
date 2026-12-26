use super::*;

pub(super) fn assert_section_header_edge_clicks(
    storybook: &mut super::super::super::StorybookWindow,
    section_id: &str,
    edge: HorizontalEdge,
    expected_collapsed: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let (x, y) = section_header_edge_point(storybook, section_id, edge)?;
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(x, y, WINDOW_WIDTH, WINDOW_HEIGHT),
        "section header {edge:?} edge must expose pointer cursor: {section_id}"
    );
    let _ = storybook.settings_state.set_hovered_node_id(None);
    assert!(storybook.update_sidebar_settings_hover_for_canvas_point(
        x,
        y,
        WINDOW_WIDTH,
        WINDOW_HEIGHT
    ));
    assert_eq!(
        Some(UiNodeId::new(format!("settings-section:{section_id}"))),
        storybook.settings_state.hovered_node_id()
    );
    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(x, y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )?);
    assert_eq!(
        expected_collapsed,
        storybook.settings_state.is_collapsed(section_id),
        "section header {edge:?} edge click must set collapsed={expected_collapsed}: {section_id}"
    );
    assert_eq!("toggle-settings-section", storybook.last_command_label);
    Ok(())
}

pub(super) fn assert_section_header_toggles(
    storybook: &mut super::super::super::StorybookWindow,
    section_id: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    assert!(
        !storybook.settings_state.is_collapsed(section_id),
        "section must start open: {section_id}"
    );
    let target = settings_section_target(storybook, section_id)?;
    let Some(SettingsListAction::ToggleSection {
        section_id: action_section_id,
    }) = target.action.as_ref()
    else {
        return Err(
            std::io::Error::other(format!("expected toggle action for {section_id}")).into(),
        );
    };
    assert_eq!(section_id, action_section_id);

    let (x, y) = settings_section_point(storybook, section_id)?;
    let normal = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert!(storybook.update_sidebar_settings_hover_for_canvas_point(
        x,
        y,
        WINDOW_WIDTH,
        WINDOW_HEIGHT
    ));
    assert_eq!(
        Some(UiNodeId::new(format!("settings-section:{section_id}"))),
        storybook.settings_state.hovered_node_id()
    );
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(x, y, WINDOW_WIDTH, WINDOW_HEIGHT),
        "section header must expose pointer cursor: {section_id}"
    );
    let hovered = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert!(
        pixel_diff_count(&normal, &hovered) > 0,
        "section header hover must affect rendered pixels: {section_id}"
    );

    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(x, y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )?);
    assert!(
        storybook.settings_state.is_collapsed(section_id),
        "section click must collapse: {section_id}"
    );
    assert_eq!("toggle-settings-section", storybook.last_command_label);

    let (open_x, open_y) = settings_section_point(storybook, section_id)?;
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(open_x, open_y, WINDOW_WIDTH, WINDOW_HEIGHT),
        "collapsed section header must remain clickable: {section_id}"
    );
    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(open_x, open_y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )?);
    assert!(
        !storybook.settings_state.is_collapsed(section_id),
        "second section click must reopen: {section_id}"
    );
    assert_eq!("toggle-settings-section", storybook.last_command_label);
    Ok(())
}
