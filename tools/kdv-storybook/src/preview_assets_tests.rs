use super::*;

#[test]
fn preview_lazy_build_keeps_diagrams_pending_without_blocking()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = PreviewBuilder::default().build_lazy_with_mode_and_search(
        &StorybookFixture {
            label: "katana/sample_diagrams.md".to_string(),
            path: fixture_path("assets/fixtures/katana/sample_diagrams.md"),
        },
        ViewerViewport {
            width: 800.0,
            height: 600.0,
        },
        true,
        ViewerInteractionConfig::default(),
        katana_document_viewer::ViewerMode::Document,
        katana_document_viewer::ViewerSearchState::default(),
    )?;

    assert!(scene.asset_request_count >= 3);
    assert_eq!(0, scene.loaded_asset_count);
    assert_eq!(0, scene.image_surface_count);
    assert!(scene.surface.is_none());
    assert!(role_count(scene.tree.root(), "media-pending") >= 3);
    Ok(())
}

#[test]
fn preview_loaded_build_does_not_count_deferred_diagrams_as_pending()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = build_scene("katana/sample_diagrams.md")?;

    assert_eq!(
        0, scene.asset_request_count,
        "loaded Storybook scene must not keep offscreen deferred assets pending",
    );
    assert!(scene.loaded_asset_count > 0);
    Ok(())
}

#[test]
fn preview_loaded_build_exposes_preview_surface_for_score_gate()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = PreviewBuilder::default().build(
        &StorybookFixture {
            label: "katana/sample.md".to_string(),
            path: fixture_path("assets/fixtures/katana/sample.md"),
        },
        ViewerViewport {
            width: 800.0,
            height: 600.0,
        },
        true,
        ViewerInteractionConfig::default(),
    )?;
    let surface = scene.surface.ok_or("preview surface missing")?;

    assert!(surface.width > 0);
    assert!(surface.height > 0);
    assert_eq!(
        surface.width as usize * surface.height as usize * 4,
        surface.rgba.len()
    );
    Ok(())
}

#[test]
fn preview_surface_attach_does_not_double_scroll_extent_when_viewport_covers_surface()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = StorybookFixture {
        label: "katana/sample_basic.md".to_string(),
        path: fixture_path("assets/fixtures/katana/sample_basic.md"),
    };
    let scene = PreviewBuilder::default().build_scene(PreviewBuildRequest {
        fixture: &fixture,
        viewport: ViewerViewport {
            width: 800.0,
            height: 20_000.0,
        },
        dark: true,
        theme: None,
        interaction: ViewerInteractionConfig::default(),
        mode: ViewerMode::Document,
        typography: ViewerTypographyConfig::default(),
        search: ViewerSearchState::default(),
        diagram_viewports: Default::default(),
        image_viewports: Default::default(),
        task_state_overrides: Default::default(),
        accordion_open_overrides: Default::default(),
        copied_code_node_ids: Default::default(),
        asset_mode: PreviewBuildAssetMode::Lazy,
        attach_surface: true,
        export_surface: true,
    })?;
    let surface = scene.surface.ok_or("preview surface missing")?;

    let scaled_surface_height = surface.content_height as f32 * 800.0 / surface.width as f32;
    assert!(
        scaled_surface_height <= 20_000.0,
        "test fixture must fit in viewport to validate no-tail contract"
    );
    assert_eq!(scaled_surface_height, scene.content_height);
    Ok(())
}

#[test]
fn preview_lazy_build_keeps_diagram_fixture_pending_without_blocking()
-> Result<(), Box<dyn std::error::Error>> {
    StorybookFrameRenderer::prewarm();
    let scene = PreviewBuilder::default().build_lazy_with_mode_and_search(
        &StorybookFixture {
            label: "katana/sample_diagrams.md".to_string(),
            path: fixture_path("assets/fixtures/katana/sample_diagrams.md"),
        },
        ViewerViewport {
            width: 800.0,
            height: 600.0,
        },
        true,
        ViewerInteractionConfig::default(),
        katana_document_viewer::ViewerMode::Document,
        katana_document_viewer::ViewerSearchState::default(),
    )?;

    assert!(scene.asset_request_count >= 3);
    Ok(())
}
