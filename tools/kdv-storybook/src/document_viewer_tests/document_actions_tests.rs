use super::*;

#[test]
fn document_viewer_scroll_extent_uses_node_plan_not_source_line_estimate()
-> Result<(), Box<dyn std::error::Error>> {
    let output = preview_output_with_content_height("Body", 10_000.0)?;
    let plan = DocumentViewerStorybookHost::default().project(&output, &config())?;
    assert_eq!(plan.node_plan.content_height, plan.content_height);
    assert!(plan.content_height < output.content_height);
    Ok(())
}

#[test]
fn document_viewer_scroll_extent_keeps_bottom_tail_space_for_long_document()
-> Result<(), Box<dyn std::error::Error>> {
    let output = preview_output_with_content_height(&long_document(), 1.0)?;
    let viewer_config = config();
    let plan = DocumentViewerStorybookHost::default().project(&output, &viewer_config)?;
    let document_height = plan.node_plan.content_height;
    let last_anchor_y = plan
        .node_plan
        .nodes
        .iter()
        .map(|node| node.rect.y)
        .max_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal))
        .ok_or("missing last anchor")?;

    assert!(document_height > viewer_config.viewport.height);
    assert_eq!(
        last_anchor_y,
        plan.content_height - viewer_config.viewport.height
    );
    Ok(())
}

#[test]
fn document_viewer_scroll_extent_uses_runtime_surface_extent_when_attached()
-> Result<(), Box<dyn std::error::Error>> {
    let mut output = preview_output_with_content_height(&long_document(), 12_000.0)?;
    output.content_height = 480.0;
    output.surface = Some(PreviewSurfaceImage {
        fingerprint: "surface".to_string(),
        width: RUNTIME_SURFACE_WIDTH,
        height: RUNTIME_SURFACE_HEIGHT,
        origin_y: 0,
        content_height: RUNTIME_SURFACE_CONTENT_HEIGHT,
        rgba: Vec::new(),
    });

    let plan =
        DocumentViewerStorybookHost::default().project(&output, &config().export_surface(true))?;

    assert_eq!(480.0, plan.content_height);
    Ok(())
}

#[test]
fn document_viewer_host_returns_task_toggle_hit_and_pointer_cursor()
-> Result<(), Box<dyn std::error::Error>> {
    let output = preview_output("- [ ] todo")?;
    let area = render_area();
    let config = config().interaction(ViewerInteractionConfig {
        hover_highlight_enabled: false,
        selection_enabled: false,
        image_controls_enabled: false,
        diagram_controls_enabled: false,
        code_controls_enabled: false,
    });
    let host = DocumentViewerStorybookHost::default();
    let hit = host
        .host_action_hits(&output, &config, area)?
        .into_iter()
        .find(|hit| hit.action.action_id == UI_TASK_TOGGLE_ACTION_ID)
        .ok_or_else(|| std::io::Error::other("missing host action hit"))?;
    let (x, y) = hit.center_point();

    assert_eq!(UI_TASK_TOGGLE_ACTION_ID, hit.action.action_id);
    assert_eq!(
        UiCursor::Pointer,
        host.cursor_at(&output, &config, area, x, y)?
    );
    assert_eq!(
        Some(hit.action.target.clone()),
        host.hovered_action_node_id_at(&output, &config, area, x, y)?
    );
    Ok(())
}

#[test]
fn document_viewer_host_renders_projected_tree_with_config_theme()
-> Result<(), Box<dyn std::error::Error>> {
    let output = preview_output("Body")?;
    let mut canvas = Canvas::new(render_area().width, render_area().height, 0x00000000);
    let plan = DocumentViewerStorybookHost::default().render(
        &mut canvas,
        &output,
        &config().theme(ThemeSnapshot::dark()),
        render_area(),
    )?;

    assert_eq!("dark", plan.paint_request.tree().root().props().theme_id);
    Ok(())
}

#[test]
fn document_viewer_slideshow_exposes_real_control_host_actions()
-> Result<(), Box<dyn std::error::Error>> {
    let output = preview_output_with_mode("Slide\n\nNext", ViewerMode::Slideshow)?;
    let actions = DocumentViewerStorybookHost::default()
        .host_action_hits(&output, &config(), render_area())?
        .into_iter()
        .map(|hit| hit.action.action_id)
        .collect::<Vec<_>>();

    assert!(actions.contains(&ViewerSlideshowControlAction::PreviousPage.host_action_id()));
    assert!(actions.contains(&ViewerSlideshowControlAction::NextPage.host_action_id()));
    assert!(actions.contains(&ViewerSlideshowControlAction::Close.host_action_id()));
    Ok(())
}

#[test]
fn document_viewer_alerts_normalize_gfm_kind_contracts() -> Result<(), Box<dyn std::error::Error>> {
    assert_alert_contract("NOTE", "Note\nbody", "alert-note", UiTone::Accent)?;
    assert_alert_contract("TIP", "Tip\nbody", "alert-tip", UiTone::Success)?;
    assert_alert_contract(
        "IMPORTANT",
        "Important\nbody",
        "alert-important",
        UiTone::Accent,
    )?;
    assert_alert_contract("WARNING", "Warning\nbody", "alert-warning", UiTone::Warning)?;
    assert_alert_contract("CAUTION", "Caution\nbody", "alert-caution", UiTone::Danger)?;
    Ok(())
}
