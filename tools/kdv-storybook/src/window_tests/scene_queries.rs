use super::*;

const SCENE_WIDTH: usize = 1000;
const SCENE_HEIGHT: usize = 900;

pub(super) fn asset_key_for_scroll(
    storybook: &StorybookWindow,
    _scroll_y: f32,
) -> StorybookAssetJobKey {
    asset_key_for_fixture_scroll(storybook, "katana/sample_diagrams.md", 0.0)
}

pub(super) fn asset_key_for_fixture_scroll(
    storybook: &StorybookWindow,
    fixture_label: &str,
    _scroll_y: f32,
) -> StorybookAssetJobKey {
    StorybookAssetJobKey::new(StorybookAssetJobKeyInput {
        fixture_label: fixture_label.to_string(),
        dark: storybook.dark,
        mode: storybook.mode.clone(),
        typography: storybook.typography,
        search: &storybook.search,
        diagram_viewports: &storybook.diagram_viewports,
        image_viewports: &storybook.image_viewports,
        task_state_overrides: &storybook.task_state_overrides,
        accordion_open_overrides: &storybook.accordion_open_overrides,
        viewport: ViewerViewport {
            width: preview_content_width(SCENE_WIDTH) as f32,
            height: preview_content_height(SCENE_HEIGHT) as f32,
        },
    })
}

pub(super) fn slideshow_max_page(
    storybook: &StorybookWindow,
) -> Result<usize, Box<dyn std::error::Error>> {
    let Some(scene) = storybook.scene.as_ref() else {
        return Err("scene missing".into());
    };
    Ok(scene.slideshow_max_page)
}

pub(super) fn slideshow_storybook_at_first_page(
    width: usize,
    height: usize,
) -> Result<StorybookWindow, Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample.md"),
        PreviewBuilder::default(),
    );
    storybook.mode = ViewerMode::Slideshow;
    storybook.update_frame_size(width, height);
    storybook.update_scene(width, height)?;
    assert!(slideshow_max_page(&storybook)? > 0);
    Ok(storybook)
}

pub(super) fn slideshow_action_pointer(
    scene: &crate::preview::PreviewScene,
    action: ViewerSlideshowControlAction,
    scroll_y: f32,
) -> Result<StorybookPointer, Box<dyn std::error::Error>> {
    let action_id = action.host_action_id();
    let area = StorybookPreviewArea::for_window(SCENE_WIDTH, SCENE_HEIGHT, 0.0);
    let hits = StorybookHostActionHits::viewport_hits_for_preview_width(
        scene,
        area.width,
        area.height,
        scroll_y,
    );
    let hit = hits
        .as_ref()
        .iter()
        .find(|hit| hit.action.action_id == action_id)
        .ok_or_else(|| std::io::Error::other("slideshow action hit missing"))?;
    let (center_x, center_y) = hit.center_point();
    let area = StorybookPreviewArea::for_window(SCENE_WIDTH, SCENE_HEIGHT, 0.0);
    let (x, y) = area.canvas_point_for_document_point(center_x, center_y);
    Ok(StorybookPointer::new(x, y, StorybookMouseButton::Left))
}

pub(super) fn assert_preview_scroll_within_scene(
    storybook: &StorybookWindow,
    height: usize,
) -> Result<(), Box<dyn std::error::Error>> {
    let Some(scene) = storybook.scene.as_ref() else {
        return Err("scene missing".into());
    };
    let viewport_height = preview_content_height(height) as f32;
    let max_scroll = (scene.content_height - viewport_height).max(0.0);
    assert!(
        storybook.scroll_y <= max_scroll + f32::EPSILON,
        "preview scroll was not clamped: scroll_y={} max_scroll={max_scroll}",
        storybook.scroll_y
    );
    Ok(())
}

pub(super) fn storybook_scene_mode(
    storybook: &StorybookWindow,
) -> Result<ViewerMode, Box<dyn std::error::Error>> {
    let Some(scene) = storybook.scene.as_ref() else {
        return Err("scene missing".into());
    };
    Ok(scene.mode.clone())
}

pub(super) fn storybook_scene_theme_id(
    storybook: &StorybookWindow,
) -> Result<String, Box<dyn std::error::Error>> {
    let Some(scene) = storybook.scene.as_ref() else {
        return Err("scene missing".into());
    };
    Ok(scene.theme.id.as_str().to_string())
}
