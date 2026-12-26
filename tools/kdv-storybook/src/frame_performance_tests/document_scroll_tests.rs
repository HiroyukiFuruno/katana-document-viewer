use super::*;

#[test]
#[ignore = "release-only performance gate"]
fn repeated_storybook_scroll_frames_stay_inside_interactive_budget()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = StorybookFixture {
        label: "katana/sample_diagrams.md".to_string(),
        path: fixture_path("katana/sample_diagrams.md"),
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

    let started = Instant::now();
    for index in 0..SCROLL_FRAME_COUNT {
        render_scroll_frame_with_sidebar(&fixture, &scene, (index as f32 + 1.0) * 96.0, &sidebar);
    }
    let elapsed = started.elapsed();

    assert!(
        elapsed <= STORYBOOK_SCROLL_BUDGET,
        "{SCROLL_FRAME_COUNT} Storybook scroll frames took {elapsed:?}, budget {STORYBOOK_SCROLL_BUDGET:?}"
    );
    Ok(())
}

#[test]
#[ignore = "release-only performance gate"]
fn deep_storybook_scroll_frames_stay_inside_interactive_budget()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = StorybookFixture {
        label: "katana/sample.md".to_string(),
        path: fixture_path("katana/sample.md"),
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
    let max_scroll = (scene.content_height - PREVIEW_HEIGHT).max(0.0);
    let base_scroll = max_scroll.min(10_000.0);

    assert!(
        base_scroll > PREVIEW_HEIGHT,
        "deep scroll fixture must be taller than the viewport: content_height={}",
        scene.content_height
    );

    let sidebar = render_sidebar_for_scroll(&fixture, &scene);
    render_scroll_frame_with_sidebar(&fixture, &scene, base_scroll, &sidebar);
    let mut frame_times = Vec::new();
    let started = Instant::now();
    for index in 0..DEEP_SCROLL_FRAME_COUNT {
        let frame_started = Instant::now();
        render_scroll_frame_with_sidebar(
            &fixture,
            &scene,
            base_scroll + (index as f32 * 48.0),
            &sidebar,
        );
        frame_times.push(frame_started.elapsed());
    }
    let elapsed = started.elapsed();

    assert!(
        elapsed <= DEEP_SCROLL_BUDGET,
        "{DEEP_SCROLL_FRAME_COUNT} deep Storybook scroll frames took {elapsed:?}, frames {frame_times:?}, visible {}, budget {DEEP_SCROLL_BUDGET:?}",
        visible_target_summary(&scene.targets, base_scroll, PREVIEW_HEIGHT)
    );
    Ok(())
}
