use super::*;

#[test]
fn loaded_asset_scene_cache_separates_dark_and_light_diagram_theme()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample_diagrams.md"),
        PreviewBuilder::default(),
    );
    storybook.dark = true;
    storybook.update_scene_loaded(1000, 900)?;
    let dark_key = asset_key_for_scroll(&storybook, 0.0);
    let dark_scene = storybook.scene.clone().ok_or("dark loaded scene missing")?;
    storybook.remember_loaded_asset_scene(
        dark_key.clone(),
        dark_scene.asset_request_key.clone(),
        dark_scene,
    );

    storybook.dark = false;
    storybook.update_scene(1000, 900)?;

    let light_key = asset_key_for_scroll(&storybook, 0.0);
    assert_ne!(dark_key, light_key);
    assert!(storybook.asset_job.is_some());
    assert_eq!(
        0,
        storybook
            .scene
            .as_ref()
            .ok_or("light scene missing")?
            .image_surface_count
    );
    Ok(())
}

#[test]
fn loaded_scene_after_scroll_does_not_restart_asset_job() -> Result<(), Box<dyn std::error::Error>>
{
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample_diagrams.md"),
        PreviewBuilder::default(),
    );
    storybook.update_scene_loaded(1000, 900)?;
    let scene = storybook.scene.as_ref().ok_or("scene missing")?;
    assert!(scene.image_surface_count > 0);

    storybook.scroll_y = 32.0;
    storybook.start_asset_job_for_current_viewport(1000, 900);

    assert!(storybook.asset_job.is_none());
    assert!(
        storybook
            .scene
            .as_ref()
            .is_some_and(|scene| { scene.image_surface_count > 0 })
    );
    Ok(())
}

#[test]
fn loaded_asset_scene_cache_is_bounded() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample_diagrams.md"),
        PreviewBuilder::default(),
    );
    storybook.update_scene_loaded(1280, 900)?;
    let loaded_scene = storybook.scene.clone().ok_or("loaded scene missing")?;

    for index in 0..MAX_LOADED_ASSET_SCENES + 3 {
        storybook.typography.preview_font_size = 12 + index as u16;
        let key = asset_key_for_scroll(&storybook, 0.0);
        storybook.remember_loaded_asset_scene(
            key,
            loaded_scene.asset_request_key.clone(),
            loaded_scene.clone(),
        );
    }

    assert_eq!(
        MAX_LOADED_ASSET_SCENES,
        storybook.loaded_asset_job_keys.len()
    );
    assert_eq!(MAX_LOADED_ASSET_SCENES, storybook.loaded_asset_scenes.len());
    Ok(())
}
