use super::*;

#[test]
fn storybook_window_footnote_reference_click_jumps_to_definition()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_basic.md")?;
    let scene = sample_basic_scene()?;
    let hit = pointer_for_link(&scene, "[1]", "#fn-1")?;
    let target = scene
        .target_for_internal_anchor("#fn-1")
        .ok_or_else(|| std::io::Error::other("missing footnote definition target"))?
        .clone();
    storybook.scene = Some(scene);
    storybook.scroll_y = hit.scroll_y;

    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(
            hit.pointer.x,
            hit.pointer.y,
            WINDOW_WIDTH,
            WINDOW_HEIGHT,
        )
    );
    assert!(storybook.apply_canvas_click(hit.pointer, WINDOW_WIDTH, WINDOW_HEIGHT,)?);

    assert_eq!("toc", storybook.last_command_label);
    let visible_bottom = storybook.scroll_y + preview_viewport_height(WINDOW_HEIGHT) as f32;
    assert!(storybook.scroll_y <= target.rect.y);
    assert!(
        target.rect.y < visible_bottom,
        "footnote click must bring definition into view: scroll={} target={} visible_bottom={visible_bottom}",
        storybook.scroll_y,
        target.rect.y
    );
    Ok(())
}

#[test]
fn storybook_window_footnote_backlink_click_jumps_to_reference()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_basic.md")?;
    let scene = sample_basic_scene()?;
    let hit = pointer_for_link(&scene, "↩", "#fnref-1")?;
    let target = scene
        .target_for_internal_anchor("#fnref-1")
        .ok_or_else(|| std::io::Error::other("missing footnote reference target"))?
        .clone();
    storybook.scene = Some(scene);
    storybook.scroll_y = hit.scroll_y;

    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(
            hit.pointer.x,
            hit.pointer.y,
            WINDOW_WIDTH,
            WINDOW_HEIGHT,
        )
    );
    assert!(storybook.apply_canvas_click(hit.pointer, WINDOW_WIDTH, WINDOW_HEIGHT,)?);

    assert_eq!("toc", storybook.last_command_label);
    let visible_bottom = storybook.scroll_y + preview_viewport_height(WINDOW_HEIGHT) as f32;
    assert!(storybook.scroll_y <= target.rect.y);
    assert!(
        target.rect.y < visible_bottom,
        "footnote backlink must bring reference into view: scroll={} target={} visible_bottom={visible_bottom}",
        storybook.scroll_y,
        target.rect.y
    );
    Ok(())
}

#[test]
fn storybook_window_sample_footnote_reference_click_jumps_after_loaded_assets()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample.md")?;
    storybook.update_scene_loaded(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let scene = storybook
        .scene
        .as_ref()
        .ok_or_else(|| std::io::Error::other("sample scene missing after loaded assets"))?
        .clone();
    assert!(
        scene.loaded_asset_count > 0 || scene.failed_asset_count > 0,
        "sample.md must exercise the loaded-asset coordinate path"
    );
    assert_sample_footnote_click(&mut storybook, &scene, "[1]", "#fn-1")?;
    assert_sample_footnote_click(&mut storybook, &scene, "↩", "#fnref-1")?;
    Ok(())
}

#[test]
fn storybook_window_sample_footnote_reference_click_uses_kuc_hit_rect_without_loaded_assets()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample.md")?;
    let scene = sample_scene()?;
    storybook.scene = Some(scene.clone());

    assert_sample_footnote_click(&mut storybook, &scene, "[1]", "#fn-1")?;
    assert_sample_footnote_click(&mut storybook, &scene, "↩", "#fnref-1")?;
    Ok(())
}
