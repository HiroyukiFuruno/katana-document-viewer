use super::*;

#[test]
fn direct_image_asset_job_reaches_image_surface() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with_real_labels(&["direct/kdv-icon.png"]),
        PreviewBuilder::default(),
    );
    storybook.update_frame_size(1000, 900);
    storybook.update_scene(1000, 900)?;
    assert!(storybook.asset_job.is_some());

    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if storybook.apply_asset_job()? {
            let scene = storybook.scene.as_ref().ok_or("scene missing")?;
            assert_eq!(0, scene.asset_request_count);
            assert_eq!(0, scene.failed_asset_count);
            assert!(scene.loaded_asset_count > 0);
            assert!(scene.image_surface_count > 0);
            return Ok(());
        }
        std::thread::yield_now();
    }

    Err("direct image asset job did not complete before deadline".into())
}

#[test]
fn direct_image_loaded_scene_reaches_image_surface() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with_real_labels(&["direct/kdv-icon.png"]),
        PreviewBuilder::default(),
    );
    storybook.update_scene_loaded(1000, 900)?;

    let scene = storybook.scene.as_ref().ok_or("scene missing")?;
    assert_eq!(0, scene.asset_request_count);
    assert_eq!(0, scene.failed_asset_count);
    assert!(scene.loaded_asset_count > 0);
    assert!(scene.image_surface_count > 0);
    Ok(())
}

#[test]
fn curated_loaded_scenes_do_not_break_direct_image_fixture()
-> Result<(), Box<dyn std::error::Error>> {
    let label = "direct/kdv-icon.png";
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with_real_labels(&[label]),
        PreviewBuilder::default(),
    );
    storybook.update_scene_loaded(1280, 900)?;

    let canvas = storybook.render_canvas(1280, 900);
    StorybookFramePixelGuard::assert_fixture_content(label, &canvas, storybook.dark)?;
    let scene = storybook.scene.as_ref().ok_or("scene missing")?;
    StorybookSmokeAssertions::assert_fixture_visible(label, scene)?;
    assert_eq!(0, scene.asset_request_count);
    assert_eq!(0, scene.failed_asset_count);
    assert!(scene.loaded_asset_count > 0);
    assert!(scene.image_surface_count > 0);
    Ok(())
}

#[test]
fn scene_viewport_matches_rendered_preview_content_area() -> Result<(), Box<dyn std::error::Error>>
{
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample.md"),
        PreviewBuilder::default(),
    );

    storybook.update_scene(1000, 900)?;
    let scene = storybook.scene.as_ref().ok_or("scene missing")?;
    let scroll_area = &scene.tree.root().props().scroll_area;

    assert_eq!(
        preview_content_width(1000) as u32,
        scroll_area.viewport_width
    );
    assert_eq!(
        preview_content_height(900) as u32,
        scroll_area.viewport_height
    );
    Ok(())
}
