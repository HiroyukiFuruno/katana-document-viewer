use super::*;

#[test]
fn storybook_window_settings_section_header_hover_and_click_use_kuc_action_target()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_catalog()?;
    storybook.update_scene(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    assert!(!storybook.settings_state.is_collapsed("display"));

    let target = settings_section_target(&storybook, "display")?;
    let Some(SettingsListAction::ToggleSection { section_id }) = target.action.as_ref() else {
        return Err(std::io::Error::other("expected display section toggle action").into());
    };
    assert_eq!("display", section_id);
    let (x, y) = settings_section_point(&storybook, "display")?;

    let normal = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert!(storybook.update_sidebar_settings_hover_for_canvas_point(
        x,
        y,
        WINDOW_WIDTH,
        WINDOW_HEIGHT
    ));
    assert_eq!(
        Some(UiNodeId::new("settings-section:display")),
        storybook.settings_state.hovered_node_id()
    );
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(x, y, WINDOW_WIDTH, WINDOW_HEIGHT),
        "rendered KUC settings section header must expose pointer cursor"
    );
    let hovered = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert!(
        pixel_diff_count(&normal, &hovered) > 0,
        "settings section header hover must change rendered sidebar pixels"
    );

    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(x, y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )?);
    assert!(storybook.settings_state.is_collapsed("display"));
    assert_eq!("toggle-settings-section", storybook.last_command_label);
    let collapsed = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert!(
        pixel_diff_count(&hovered, &collapsed) > 0,
        "settings section click must collapse visible fields"
    );

    let (open_x, open_y) = settings_section_point(&storybook, "display")?;
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(open_x, open_y, WINDOW_WIDTH, WINDOW_HEIGHT),
        "collapsed KUC settings section header must remain clickable"
    );
    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(open_x, open_y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )?);
    assert!(!storybook.settings_state.is_collapsed("display"));
    assert_eq!("toggle-settings-section", storybook.last_command_label);
    Ok(())
}

#[test]
fn storybook_window_settings_section_header_e2e_toggle_matrix()
-> Result<(), Box<dyn std::error::Error>> {
    for section_id in ["display", "interaction", "state"] {
        let mut storybook = storybook_with_minimal_catalog();

        assert_section_header_toggles(&mut storybook, section_id)?;
    }
    Ok(())
}

#[test]
fn storybook_window_settings_section_header_edge_click_matrix()
-> Result<(), Box<dyn std::error::Error>> {
    for (index, section_id) in ["display", "interaction", "state"].iter().enumerate() {
        let mut storybook = storybook_with_minimal_catalog();
        let (collapse_edge, reopen_edge) = if index % 2 == 0 {
            (HorizontalEdge::Left, HorizontalEdge::Right)
        } else {
            (HorizontalEdge::Right, HorizontalEdge::Left)
        };

        assert_section_header_edge_clicks(&mut storybook, section_id, collapse_edge, true)?;
        assert_section_header_edge_clicks(&mut storybook, section_id, reopen_edge, false)?;
    }
    Ok(())
}
