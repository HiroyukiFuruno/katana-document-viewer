use super::*;

#[test]
fn completed_asset_job_key_prevents_same_viewport_reload() -> Result<(), Box<dyn std::error::Error>>
{
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample_diagrams.md"),
        PreviewBuilder::default(),
    );
    storybook.update_scene(1000, 900)?;
    assert!(storybook.asset_job.is_some());

    let key = asset_key_for_scroll(&storybook, storybook.scroll_y);
    let scene = storybook.scene.clone().ok_or("scene missing")?;
    storybook.asset_job = None;
    storybook.loaded_asset_job_keys.push(key.clone());
    storybook
        .loaded_asset_scenes
        .push(StorybookLoadedAssetScene {
            key,
            scope_key: scene.asset_request_key.clone(),
            scene,
        });

    storybook.start_asset_job_for_current_viewport(1000, 900);

    assert!(storybook.asset_job.is_none());
    Ok(())
}

#[test]
fn completed_asset_job_cache_survives_preview_scroll() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample_diagrams.md"),
        PreviewBuilder::default(),
    );
    storybook.update_scene(1000, 900)?;
    let key = asset_key_for_scroll(&storybook, 0.0);
    let scene = storybook.scene.clone().ok_or("scene missing")?;
    let initial_scope = scene.asset_request_key.clone();
    storybook.asset_job = None;
    storybook.loaded_asset_job_keys.push(key.clone());
    storybook
        .loaded_asset_scenes
        .push(StorybookLoadedAssetScene {
            key,
            scope_key: initial_scope.clone(),
            scene,
        });

    storybook.scroll_y = 0.0;
    storybook.start_asset_job_for_current_viewport(1000, 900);
    assert!(storybook.asset_job.is_none());

    storybook.scroll_y = 1200.0;
    storybook.update_scene(1000, 900)?;
    let scrolled_scope = storybook
        .scene
        .as_ref()
        .ok_or("scrolled scene missing")?
        .asset_request_key
        .clone();
    assert_eq!(initial_scope, scrolled_scope);
    storybook.start_asset_job_for_current_viewport(1000, 900);
    assert!(storybook.asset_job.is_none());
    Ok(())
}

#[test]
fn completed_asset_job_key_restores_cached_loaded_scene() -> Result<(), Box<dyn std::error::Error>>
{
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample_diagrams.md"),
        PreviewBuilder::default(),
    );
    storybook.update_scene(1000, 900)?;
    let key = asset_key_for_scroll(&storybook, 0.0);
    let pending_scene = storybook.scene.clone().ok_or("pending scene missing")?;
    let scope_key = pending_scene.asset_request_key.clone();
    let mut loaded_scene = pending_scene.clone();
    loaded_scene.asset_request_count = 0;
    loaded_scene.image_surface_count = 7;
    storybook.loaded_asset_job_keys.push(key.clone());
    storybook
        .loaded_asset_scenes
        .push(StorybookLoadedAssetScene {
            key,
            scope_key,
            scene: loaded_scene.clone(),
        });

    storybook.update_scene(1000, 900)?;

    assert!(storybook.asset_job.is_none());
    assert_eq!(
        loaded_scene.image_surface_count,
        storybook
            .scene
            .as_ref()
            .ok_or("scene missing")?
            .image_surface_count
    );
    Ok(())
}
