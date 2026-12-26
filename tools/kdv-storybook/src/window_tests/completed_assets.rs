use super::*;

#[test]
fn asset_job_result_updates_scene_and_clears_pending_count()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/drawio/basic/03-basic-flow.drawio"),
        PreviewBuilder::default(),
    );
    storybook.update_frame_size(1000, 900);
    storybook.update_scene(1000, 900)?;
    assert!(storybook.asset_job.is_some());
    assert!(
        storybook
            .scene
            .as_ref()
            .is_some_and(|scene| scene.asset_request_count > 0)
    );

    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if storybook.apply_asset_job()? {
            let scene = storybook.scene.as_ref().ok_or("scene missing")?;
            assert_eq!(0, scene.asset_request_count);
            assert!(scene.loaded_asset_count > 0);
            assert!(scene.image_surface_count > 0);
            let stats = storybook.preview.builder_cache_stats()?;
            assert!(stats.parsed_hits >= 1);
            assert_eq!(1, stats.parsed_misses);
            return Ok(());
        }
        std::thread::yield_now();
    }

    Err("asset job did not complete before deadline".into())
}

#[test]
fn asset_job_result_invalidates_scene_dependent_render_caches()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/drawio/basic/03-basic-flow.drawio"),
        PreviewBuilder::default(),
    );
    storybook.update_frame_size(1000, 900);
    storybook.update_scene(1000, 900)?;
    let pending_scene = storybook.scene.as_ref().ok_or("scene missing")?.clone();

    let _ = storybook.render_canvas(1000, 900);
    storybook.frame_cache = Some(StorybookFrameCache::new(Canvas::new_scaled(
        1000, 900, 2.0, 0,
    )));
    storybook.document_interaction_surface_cache =
        Some(StorybookDocumentInteractionSurfaceCache::new(
            1000,
            900,
            storybook.scroll_y,
            &pending_scene,
            Arc::new(Vec::new()),
            Vec::new(),
        ));
    storybook.update_sidebar_hover(Some((24.0, 120.0)), 1000, 900);

    assert!(storybook.frame_cache.is_some());
    assert!(storybook.document_interaction_surface_cache.is_some());
    assert!(storybook.sidebar_interaction_cache.is_some());
    assert!(storybook.sidebar_interaction_surface_cache.is_some());
    assert!(!storybook.sidebar_frame_cache.is_empty());

    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if storybook.apply_asset_job()? {
            assert!(
                storybook.frame_cache.is_none(),
                "loaded asset scene must not keep the pending frame cache"
            );
            assert!(
                storybook.document_interaction_surface_cache.is_none(),
                "loaded asset scene must not keep pending document hit surfaces"
            );
            assert!(
                storybook.sidebar_interaction_cache.is_none(),
                "loaded asset scene must not keep pending sidebar hit cache"
            );
            assert!(
                storybook.sidebar_interaction_surface_cache.is_none(),
                "loaded asset scene must not keep pending sidebar hit surface"
            );
            assert!(
                storybook.sidebar_frame_cache.is_empty(),
                "loaded asset scene must redraw sidebar status from the latest scene"
            );
            return Ok(());
        }
        std::thread::yield_now();
    }

    Err("asset job did not complete before deadline".into())
}

#[test]
fn asset_job_timeout_closes_pending_scene_without_window_error()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/drawio/basic/03-basic-flow.drawio"),
        PreviewBuilder::default(),
    );
    storybook.update_frame_size(1000, 900);
    storybook.update_scene(1000, 900)?;
    let pending_scene = storybook.scene.clone().ok_or("pending scene missing")?;
    let pending_count = pending_scene.asset_request_count;
    let key = asset_key_for_fixture_scroll(
        &storybook,
        "katana/drawio/basic/03-basic-flow.drawio",
        storybook.scroll_y,
    );
    let (_sender, receiver) = std::sync::mpsc::channel();
    storybook.asset_job = Some(StorybookAssetJob::from_receiver_for_test(
        key.clone(),
        pending_scene.asset_request_key,
        receiver,
        Instant::now() - Duration::from_millis(20),
        Duration::from_millis(1),
    ));

    assert!(storybook.apply_asset_job()?);

    let scene = storybook.scene.as_ref().ok_or("scene missing")?;
    assert!(storybook.asset_job.is_none());
    assert_eq!(0, scene.asset_request_count);
    assert!(scene.failed_asset_count >= pending_count.max(1));
    assert!(
        storybook
            .loaded_asset_scenes
            .iter()
            .any(|loaded| loaded.key == key)
    );
    Ok(())
}
