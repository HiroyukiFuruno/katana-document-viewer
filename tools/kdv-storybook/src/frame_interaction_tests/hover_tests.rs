use super::*;

#[test]
fn media_control_hover_reaches_kuc_interactive_preset_border_pixels()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = FrameInteractionTestSupport::build_scene_with_interaction(
        "direct/sample.md",
        ViewerInteractionConfig::default(),
    )?;
    let hit = diagram_host_action_hit(&scene)?;
    let normal = FrameInteractionTestSupport::render_scene("direct/sample.md", &scene);
    let hovered = FrameInteractionTestSupport::render_scene_with_action_hover(
        "direct/sample.md",
        &scene,
        &hit.action.target,
    );
    let preview_area = StorybookPreviewArea::for_window(FRAME_WIDTH, FRAME_HEIGHT, 0.0);
    let host_hit = (
        preview_area.x + hit.rect.x,
        preview_area.y + hit.rect.y,
        preview_area.x + hit.rect.x + hit.rect.width,
        preview_area.y + hit.rect.y + hit.rect.height,
    );
    let normal_count = preview_color_count_in_rect(&normal, HOVER_BORDER_PIXEL, host_hit);
    let hovered_count = preview_color_count_in_rect(&hovered, HOVER_BORDER_PIXEL, host_hit);
    let diff_bounds = preview_diff_bounds(&normal, &hovered);

    assert!(
        hovered_count > normal_count,
        "host action hover must increase KUC border pixels inside its host hit: normal={normal_count} hovered={hovered_count} hit={host_hit:?}"
    );
    let Some((left, top, right, bottom, _)) = diff_bounds else {
        return Err(format!("hovered KUC host action must change pixels: hit={host_hit:?}").into());
    };
    assert!(
        left >= host_hit.0 && top >= host_hit.1 && right < host_hit.2 && bottom < host_hit.3,
        "hovered KUC node may change only its host hit: diff=({left}, {top}, {right}, {bottom}) hit={host_hit:?}"
    );
    Ok(())
}

#[test]
fn host_action_hits_overlap_rendered_frame_pixels() -> Result<(), Box<dyn std::error::Error>> {
    for path in [
        "katana/sample_basic.md",
        "direct/html-alignment.html",
        "direct/sample.md",
    ] {
        assert_host_action_hits_visible(path)?;
    }
    Ok(())
}

#[test]
fn hover_highlight_covers_scrolled_target_block_row() -> Result<(), Box<dyn std::error::Error>> {
    let scene = FrameInteractionTestSupport::build_scene_with_interaction(
        "katana/sample_basic.md",
        ViewerInteractionConfig::default(),
    )?;
    let target = hovered_target_node_hit(&scene)?;
    let hovered_node_id = hovered_node_id_for_hit(&scene, &target)?;
    let scroll_y = target.rect.y.saturating_sub(64) as f32;
    let normal = FrameInteractionTestSupport::render_scene_with_hover_and_scroll(
        "katana/sample_basic.md",
        &scene,
        "",
        scroll_y,
    );
    let hovered = FrameInteractionTestSupport::render_scene_with_hover_and_scroll(
        "katana/sample_basic.md",
        &scene,
        hovered_node_id.as_str(),
        scroll_y,
    );

    let render_scroll_y = render_scroll_delta(&scene, scroll_y);
    let target_bounds =
        hover_target_preview_bounds(&scene, &hovered_node_id, &target, render_scroll_y, &normal);
    let (inside, outside) =
        preview_hover_diff_by_expected_target_rect(&normal, &hovered, &target_bounds);
    let diff_bounds = preview_diff_bounds(&normal, &hovered);
    assert!(
        inside > 0,
        "hover highlight produced no pixel diff inside target rect"
    );
    assert_eq!(
        0, outside,
        "hover highlight changed pixels outside target block row: {outside} target={target_bounds:?} target_rect=({}, {}, {}, {}) diff={diff_bounds:?}",
        target.rect.x, target.rect.y, target.rect.width, target.rect.height
    );
    Ok(())
}

#[test]
fn hover_highlight_clips_scrolled_target_top_edge() -> Result<(), Box<dyn std::error::Error>> {
    let scene = FrameInteractionTestSupport::build_scene_with_interaction(
        "katana/sample_basic.md",
        ViewerInteractionConfig::default(),
    )?;
    let target = hovered_target_node_hit(&scene)?;
    let hovered_node_id = hovered_node_id_for_hit(&scene, &target)?;
    let scroll_y = target.rect.y as f32 + target.rect.height as f32 / 2.0;
    let normal = FrameInteractionTestSupport::render_scene_with_hover_and_scroll(
        "katana/sample_basic.md",
        &scene,
        "",
        scroll_y,
    );
    let hovered = FrameInteractionTestSupport::render_scene_with_hover_and_scroll(
        "katana/sample_basic.md",
        &scene,
        hovered_node_id.as_str(),
        scroll_y,
    );

    let target_bounds = clipped_hover_target_preview_bounds(
        &scene,
        &hovered_node_id,
        &target,
        render_scroll_delta(&scene, scroll_y),
        &normal,
    );
    let (inside, outside) =
        preview_hover_diff_by_expected_target_rect(&normal, &hovered, &target_bounds);
    let diff_bounds = preview_diff_bounds(&normal, &hovered);
    let resolved_target = scene.target_for_node_id(&hovered_node_id).map(|target| {
        (
            target.rect.x,
            target.rect.y,
            target.rect.width,
            target.rect.height,
        )
    });
    assert!(
        inside > 0,
        "hover highlight produced no pixel diff inside clipped target rect"
    );
    assert_eq!(
        0, outside,
        "hover highlight overpainted clipped target top edge: {outside} target={target_bounds:?} diff={diff_bounds:?} hovered_node_id={hovered_node_id} resolved_target={resolved_target:?}"
    );
    Ok(())
}
