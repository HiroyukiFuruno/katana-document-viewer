use super::*;

#[test]
#[ignore = "release-only performance gate"]
fn fixture_switch_first_frame_lazy_rebuild_is_inside_600ms_budget()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with_real_labels(&["katana/sample.md", "katana/sample_diagrams.md"]),
        PreviewBuilder::default(),
    );
    storybook.update_scene(1000, 900)?;

    assert!(storybook.apply_sidebar_hit(
        SidebarHitResult::FileTree(FileTreeAction::SelectFile {
            file_id: "katana/sample_diagrams.md".to_string()
        }),
        1000,
        900,
    )?);
    assert_eq!(1, storybook.selected_index);

    let started = Instant::now();
    storybook.update_scene_for_refresh(1000, 900)?;
    let _ = storybook.render_canvas(1000, 900);
    let elapsed = started.elapsed();

    assert!(
        elapsed <= Duration::from_millis(600),
        "fixture switch first frame took {elapsed:?}, budget 600ms"
    );
    Ok(())
}

#[test]
#[ignore = "release-only performance gate"]
fn fixture_switch_pending_first_frame_is_inside_200ms_budget()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with_real_labels(&["katana/sample.md", "katana/sample_diagrams.md"]),
        PreviewBuilder::default(),
    );
    storybook.update_scene(1280, 720)?;
    let _ = storybook.render_canvas(1280, 720);

    assert!(storybook.apply_sidebar_hit(
        SidebarHitResult::FileTree(FileTreeAction::SelectFile {
            file_id: "katana/sample_diagrams.md".to_string()
        }),
        1280,
        720,
    )?);

    let started = Instant::now();
    storybook.update_scene_for_refresh(1280, 720)?;
    let update_elapsed = started.elapsed();
    let render_started = Instant::now();
    let request = frame_render_request(&storybook, 1280, 720);
    let sidebar = StorybookFrameRenderer::render_sidebar(&request);
    let sidebar_elapsed = render_started.elapsed();
    let _ = StorybookFrameRenderer::render_with_sidebar(request, &sidebar);
    let elapsed = started.elapsed();
    let render_elapsed = elapsed.saturating_sub(update_elapsed);
    let preview_elapsed = render_elapsed.saturating_sub(sidebar_elapsed);
    let scene = storybook.scene.as_ref().ok_or("scene missing")?;

    assert!(scene.asset_request_count >= 3);
    assert_eq!(0, scene.loaded_asset_count);
    assert!(node_role_count(scene.tree.root(), "media-pending") >= 3);
    assert!(
        elapsed <= Duration::from_millis(200),
        "fixture switch pending first frame took {elapsed:?}, update {update_elapsed:?}, render {render_elapsed:?}, sidebar {sidebar_elapsed:?}, preview {preview_elapsed:?}, budget 200ms"
    );
    Ok(())
}

#[test]
fn pending_asset_spinner_animates_between_frames() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = temp_markdown_fixture(
        "tmp/spinner-animation.md",
        "\
```mermaid
graph TD
  PendingA --> PendingB
```",
    )?;
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        FixtureCatalog {
            fixtures: vec![fixture],
        },
        PreviewBuilder::default(),
    );
    storybook.update_scene_for_refresh(1280, 720)?;
    let first = storybook.render_canvas(1280, 720);
    assert!(
        storybook.asset_job.is_some(),
        "diagram fixture must start an asset job after the pending frame is rendered"
    );
    assert!(storybook.update_loading_animation(true));
    let second = storybook.render_canvas(1280, 720);

    assert!(
        pixel_diff_count(&first, &second) > 0,
        "pending spinner frame must change while asset job is pending"
    );
    Ok(())
}

#[test]
#[ignore = "release-only performance/interaction gate"]
fn fixture_switch_pending_first_frame_completes_loaded_diagram_assets()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with_real_labels(&[
            "katana/sample.md",
            "katana/drawio/basic/03-basic-flow.drawio",
        ]),
        PreviewBuilder::default(),
    );
    storybook.update_scene(1280, 720)?;
    let _ = storybook.render_canvas(1280, 720);

    assert!(storybook.apply_sidebar_hit(
        SidebarHitResult::FileTree(FileTreeAction::SelectFile {
            file_id: "katana/drawio/basic/03-basic-flow.drawio".to_string()
        }),
        1280,
        720,
    )?);

    storybook.update_scene_for_refresh(1280, 720)?;
    let pending_canvas = storybook.render_canvas(1280, 720);

    let scene = storybook.scene.as_ref().ok_or("scene missing")?;
    assert!(scene.asset_request_count >= 1);
    assert_eq!(0, scene.loaded_asset_count);
    assert!(node_role_count(scene.tree.root(), "media-pending") >= 1);
    let initial_image_surface_count = scene.image_surface_count;
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if storybook.apply_asset_job()? {
            let scene = storybook.scene.as_ref().ok_or("scene missing")?;
            assert_eq!(0, scene.asset_request_count);
            assert_eq!(0, node_role_count(scene.tree.root(), "media-pending"));
            assert!(scene.image_surface_count > initial_image_surface_count);
            let loaded_canvas = storybook.render_canvas(1280, 720);
            assert!(
                pixel_diff_count(&pending_canvas, &loaded_canvas) > 64,
                "loaded diagram frame must differ from pending diagram frame"
            );
            return Ok(());
        }
        std::thread::yield_now();
    }

    Err("diagram asset job did not complete before deadline".into())
}
