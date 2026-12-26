use super::*;

pub(super) fn assert_fullscreen_close_hit_uses_katana_contract(
    scene: &PreviewScene,
) -> Result<katana_ui_core_storybook::UiTreeHostActionHit, Box<dyn std::error::Error>> {
    assert_fullscreen_close_hit_uses_katana_contract_for_size(scene, WINDOW_WIDTH)
}

pub(super) fn assert_fullscreen_close_hit_uses_katana_contract_for_size(
    scene: &PreviewScene,
    window_width: usize,
) -> Result<katana_ui_core_storybook::UiTreeHostActionHit, Box<dyn std::error::Error>> {
    let hit = fullscreen_action_hits(scene, window_width)
        .into_iter()
        .min_by_key(|hit| hit.rect.area())
        .ok_or_else(|| std::io::Error::other("fullscreen close host action missing"))?;
    assert_eq!(window_width - 20 - 32, hit.rect.x, "fullscreen close x");
    assert_eq!(20, hit.rect.y, "fullscreen close y");
    assert_eq!(32, hit.rect.width, "fullscreen close width");
    assert_eq!(32, hit.rect.height, "fullscreen close height");
    Ok(hit)
}

pub(super) fn pointer_for_fullscreen_close_in_viewport(
    scene: &PreviewScene,
) -> Result<StorybookPointer, Box<dyn std::error::Error>> {
    let hit = assert_fullscreen_close_hit_uses_katana_contract(scene)?;
    let (document_x, document_y) = hit.center_point();
    Ok(pointer_for_fullscreen_viewport_document_point(
        document_x, document_y,
    ))
}

pub(super) fn pointer_for_internal_diagram_action_in_viewport(
    scene: &PreviewScene,
    action: &str,
) -> Result<StorybookPointer, Box<dyn std::error::Error>> {
    let router = StorybookHostActionRouter::for_window(scene, WINDOW_WIDTH);
    let (document_x, document_y) = router
        .internal_diagram_point_for_action(action)
        .ok_or_else(|| std::io::Error::other("missing fullscreen internal diagram hit"))?;
    Ok(pointer_for_fullscreen_viewport_document_point(
        document_x, document_y,
    ))
}

pub(super) fn pointer_for_fullscreen_viewport_document_point(
    document_x: f32,
    document_y: f32,
) -> StorybookPointer {
    let (canvas_x, canvas_y) = fullscreen_canvas_point_for_document_point(document_x, document_y);
    StorybookPointer::new(canvas_x, canvas_y, StorybookMouseButton::Left)
}

pub(super) fn fullscreen_canvas_point_for_document_point(
    document_x: f32,
    document_y: f32,
) -> (f32, f32) {
    (document_x, document_y)
}

pub(super) fn assert_fullscreen_backdrop_hit_uses_katana_contract(
    scene: &PreviewScene,
) -> Result<katana_ui_core_storybook::UiTreeHostActionHit, Box<dyn std::error::Error>> {
    let hit = fullscreen_action_hits(scene, WINDOW_WIDTH)
        .into_iter()
        .max_by_key(|hit| hit.rect.area())
        .ok_or_else(|| std::io::Error::other("fullscreen backdrop host action missing"))?;
    assert_eq!(0, hit.rect.x, "fullscreen backdrop x");
    assert_eq!(0, hit.rect.y, "fullscreen backdrop y");
    assert_eq!(WINDOW_WIDTH, hit.rect.width, "fullscreen backdrop width");
    assert_eq!(WINDOW_HEIGHT, hit.rect.height, "fullscreen backdrop height");
    Ok(hit)
}

pub(super) fn fullscreen_action_hits(
    scene: &PreviewScene,
    preview_width: usize,
) -> Vec<katana_ui_core_storybook::UiTreeHostActionHit> {
    StorybookHostActionHits::hits_for_preview_width(scene, preview_width)
        .into_iter()
        .filter(|hit| {
            crate::media_host_action::StorybookMediaHostAction::from_host_action_plan(&hit.action)
                .is_some_and(|action| action.into_viewer_action().command == "fullscreen")
        })
        .collect()
}
