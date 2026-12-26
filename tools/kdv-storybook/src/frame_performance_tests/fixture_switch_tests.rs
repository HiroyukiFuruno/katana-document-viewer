use super::*;

#[test]
#[ignore = "release-only performance gate"]
fn lazy_storybook_switch_renders_frame_inside_interactive_budget()
-> Result<(), Box<dyn std::error::Error>> {
    warm_storybook_renderer()?;
    let fixture = StorybookFixture {
        label: "katana/sample_diagrams.md".to_string(),
        path: fixture_path("katana/sample_diagrams.md"),
    };
    let builder = PreviewBuilder::default();
    let viewport = ViewerViewport {
        width: PREVIEW_WIDTH,
        height: PREVIEW_HEIGHT,
    };
    let started = Instant::now();
    let source_started = Instant::now();
    let source = builder.source_for_fixture(&fixture)?;
    let source_elapsed = source_started.elapsed();
    let config_started = Instant::now();
    let config = PreviewBuildSupport::preview_config(
        viewport,
        0.0,
        true,
        ViewerInteractionConfig::default(),
        ViewerMode::Document,
        Default::default(),
        ViewerSearchState::default(),
    );
    let config_elapsed = config_started.elapsed();
    let output_started = Instant::now();
    let output = builder.render_output(&source, &config)?;
    let output_elapsed = output_started.elapsed();
    let request = PreviewBuildRequest {
        fixture: &fixture,
        viewport,
        dark: true,
        theme: None,
        interaction: ViewerInteractionConfig::default(),
        mode: ViewerMode::Document,
        typography: Default::default(),
        search: ViewerSearchState::default(),
        diagram_viewports: BTreeMap::new(),
        image_viewports: BTreeMap::new(),
        task_state_overrides: BTreeMap::new(),
        accordion_open_overrides: BTreeMap::new(),
        copied_code_node_ids: Default::default(),
        asset_mode: PreviewBuildAssetMode::Lazy,
        attach_surface: false,
        export_surface: false,
    };
    let scene_started = Instant::now();
    let scene = builder.scene_from_output(&source, &request, output, Default::default())?;
    let scene_elapsed = scene_started.elapsed();
    let build_elapsed = started.elapsed();
    let interaction = ViewerInteractionConfig::default();
    let render_started = Instant::now();
    let request = FrameRenderRequest {
        width: FRAME_WIDTH,
        height: FRAME_HEIGHT,
        fixtures: &[fixture],
        selected_index: 0,
        scene: Some(&scene),
        scroll_y: 0.0,
        sidebar_scroll: Default::default(),
        file_tree_state: Default::default(),
        settings_state: &Default::default(),
        dark: true,
        interaction: &interaction,
        typography: Default::default(),
        last_command_label: "none",
        task_context_menu: None,
        hovered_node_id: None,
        hovered_action_node_id: None,
        animation_phase: 0,
    };
    let sidebar_started = Instant::now();
    let sidebar = StorybookFrameRenderer::render_sidebar(&request);
    let sidebar_elapsed = sidebar_started.elapsed();
    let content_started = Instant::now();
    let _canvas = StorybookFrameRenderer::render_with_sidebar(request, &sidebar);
    let content_elapsed = content_started.elapsed();
    let render_elapsed = render_started.elapsed();
    let elapsed = started.elapsed();

    assert!(
        elapsed <= STORYBOOK_SWITCH_BUDGET,
        "lazy Storybook switch frame took {elapsed:?}, source {source_elapsed:?}, config {config_elapsed:?}, output {output_elapsed:?}, scene {scene_elapsed:?}, build {build_elapsed:?}, render {render_elapsed:?}, sidebar {sidebar_elapsed:?}, content {content_elapsed:?}, budget {STORYBOOK_SWITCH_BUDGET:?}"
    );
    Ok(())
}

pub(super) fn warm_storybook_renderer() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = StorybookFixture {
        label: "katana/sample_basic.md".to_string(),
        path: fixture_path("katana/sample_basic.md"),
    };
    let scene = PreviewBuilder::default().build_lazy_with_mode_and_search(
        &fixture,
        ViewerViewport {
            width: PREVIEW_WIDTH,
            height: PREVIEW_HEIGHT,
        },
        true,
        ViewerInteractionConfig::default(),
        ViewerMode::Document,
        ViewerSearchState::default(),
    )?;
    let sidebar = render_sidebar_for_scroll(&fixture, &scene);
    render_scroll_frame_with_sidebar(&fixture, &scene, 0.0, &sidebar);
    Ok(())
}

#[test]
#[ignore = "release-only performance gate"]
fn cached_round_trip_storybook_switch_stays_inside_interactive_budget()
-> Result<(), Box<dyn std::error::Error>> {
    let first = StorybookFixture {
        label: "katana/sample.md".to_string(),
        path: fixture_path("katana/sample.md"),
    };
    let second = StorybookFixture {
        label: "katana/sample_basic.md".to_string(),
        path: fixture_path("katana/sample_basic.md"),
    };
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        FixtureCatalog {
            fixtures: vec![first, second],
        },
        PreviewBuilder::default(),
    );

    storybook.update_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    let _ = storybook.render_canvas_for_tests(FRAME_WIDTH, FRAME_HEIGHT);
    storybook.select_fixture_index_for_tests(1);
    storybook.update_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    let _ = storybook.render_canvas_for_tests(FRAME_WIDTH, FRAME_HEIGHT);

    let started = Instant::now();
    storybook.select_fixture_index_for_tests(0);
    let scene_started = Instant::now();
    storybook.update_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    let scene_elapsed = scene_started.elapsed();
    let render_started = Instant::now();
    let _ = storybook.render_canvas_for_tests(FRAME_WIDTH, FRAME_HEIGHT);
    let render_elapsed = render_started.elapsed();
    let elapsed = started.elapsed();

    assert!(
        elapsed <= STORYBOOK_SWITCH_BUDGET,
        "cached round-trip switch took {elapsed:?}, scene {scene_elapsed:?}, render {render_elapsed:?}, sidebar_misses {}, budget {STORYBOOK_SWITCH_BUDGET:?}",
        storybook.sidebar_frame_cache_misses_for_tests()
    );
    Ok(())
}
