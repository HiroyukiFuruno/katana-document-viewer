use super::*;

#[test]
#[ignore = "release-only performance gate"]
fn interactive_window_deep_scroll_frames_stay_inside_budget()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = StorybookFixture {
        label: "katana/sample.md".to_string(),
        path: fixture_path("katana/sample.md"),
    };
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        FixtureCatalog {
            fixtures: vec![fixture],
        },
        PreviewBuilder::default(),
    );
    storybook.update_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    let max_scroll = storybook
        .scene_for_tests()
        .map(|scene| (scene.content_height - PREVIEW_HEIGHT).max(0.0))
        .unwrap_or(0.0);
    let base_scroll = max_scroll.min(10_000.0);
    storybook.scroll_y_for_tests(base_scroll);
    storybook.render_cached_scroll_canvas_scaled_for_tests(FRAME_WIDTH, FRAME_HEIGHT, 2.0)?;

    let mut frame_times = Vec::new();
    let started = Instant::now();
    for index in 0..WINDOW_SCROLL_FRAME_COUNT {
        storybook.scroll_y_for_tests(base_scroll + (index as f32 * 48.0));
        let frame_started = Instant::now();
        storybook.render_cached_scroll_canvas_scaled_for_tests(FRAME_WIDTH, FRAME_HEIGHT, 2.0)?;
        frame_times.push(frame_started.elapsed());
    }
    let elapsed = started.elapsed();

    assert!(
        elapsed <= WINDOW_SCROLL_BUDGET,
        "{WINDOW_SCROLL_FRAME_COUNT} interactive window scroll frames took {elapsed:?}, frames {frame_times:?}, budget {WINDOW_SCROLL_BUDGET:?}"
    );
    Ok(())
}

#[test]
#[ignore = "release-only performance gate"]
fn interactive_window_diagram_scroll_frames_stay_inside_budget()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = StorybookFixture {
        label: "katana/sample_diagrams.md".to_string(),
        path: fixture_path("katana/sample_diagrams.md"),
    };
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        FixtureCatalog {
            fixtures: vec![fixture],
        },
        PreviewBuilder::default(),
    );
    storybook.update_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    let max_scroll = storybook
        .scene_for_tests()
        .map(|scene| (scene.content_height - PREVIEW_HEIGHT).max(0.0))
        .unwrap_or(0.0);
    let base_scroll = max_scroll.min(1_800.0);
    storybook.scroll_y_for_tests(base_scroll);
    let _canvas = storybook.render_canvas_for_tests(FRAME_WIDTH, FRAME_HEIGHT);

    let mut frame_times = Vec::new();
    let started = Instant::now();
    for index in 0..WINDOW_SCROLL_FRAME_COUNT {
        storybook.scroll_y_for_tests(base_scroll + (index as f32 * 48.0));
        let frame_started = Instant::now();
        let _canvas = storybook.render_canvas_for_tests(FRAME_WIDTH, FRAME_HEIGHT);
        frame_times.push(frame_started.elapsed());
    }
    let elapsed = started.elapsed();

    assert!(
        elapsed <= WINDOW_SCROLL_BUDGET,
        "{WINDOW_SCROLL_FRAME_COUNT} interactive diagram scroll frames took {elapsed:?}, frames {frame_times:?}, budget {WINDOW_SCROLL_BUDGET:?}"
    );
    Ok(())
}

#[test]
#[ignore = "release-only performance gate"]
fn interactive_window_loaded_diagram_scroll_frames_stay_inside_budget()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = StorybookFixture {
        label: "katana/sample_diagrams.md".to_string(),
        path: fixture_path("katana/sample_diagrams.md"),
    };
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        FixtureCatalog {
            fixtures: vec![fixture],
        },
        PreviewBuilder::default(),
    );
    storybook.update_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    storybook.wait_loaded_asset_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    let max_scroll = storybook
        .scene_for_tests()
        .map(|scene| (scene.content_height - PREVIEW_HEIGHT).max(0.0))
        .unwrap_or(0.0);
    let base_scroll = max_scroll.min(1_800.0);
    storybook.scroll_y_for_tests(base_scroll);
    let _canvas = storybook.render_canvas_for_tests(FRAME_WIDTH, FRAME_HEIGHT);

    let mut frame_times = Vec::new();
    let started = Instant::now();
    for index in 0..WINDOW_SCROLL_FRAME_COUNT {
        storybook.scroll_y_for_tests(base_scroll + (index as f32 * 48.0));
        let frame_started = Instant::now();
        let _canvas = storybook.render_canvas_for_tests(FRAME_WIDTH, FRAME_HEIGHT);
        frame_times.push(frame_started.elapsed());
    }
    let elapsed = started.elapsed();

    assert!(
        elapsed <= WINDOW_SCROLL_BUDGET,
        "{WINDOW_SCROLL_FRAME_COUNT} interactive loaded diagram scroll frames took {elapsed:?}, frames {frame_times:?}, budget {WINDOW_SCROLL_BUDGET:?}"
    );
    Ok(())
}
