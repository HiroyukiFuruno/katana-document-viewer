use super::*;

#[test]
#[ignore = "release-only performance gate"]
fn interactive_window_loaded_diagram_scroll_hover_frames_stay_inside_budget()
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
    let hover_x = crate::layout::StorybookPreviewArea::for_window(FRAME_WIDTH, FRAME_HEIGHT, 0.0)
        .x
        .saturating_add(320) as f32;
    let hover_y = crate::layout::StorybookPreviewArea::for_window(FRAME_WIDTH, FRAME_HEIGHT, 0.0)
        .y
        .saturating_add(260) as f32;
    storybook.scroll_y_for_tests(base_scroll);
    let _canvas = storybook.render_canvas_for_tests(FRAME_WIDTH, FRAME_HEIGHT);

    let mut frame_times = Vec::new();
    let mut hover_clear_times = Vec::new();
    let mut render_times = Vec::new();
    storybook.update_document_hover_for_canvas_point(hover_x, hover_y, FRAME_WIDTH, FRAME_HEIGHT);
    let started = Instant::now();
    for index in 0..WINDOW_SCROLL_FRAME_COUNT {
        storybook.scroll_y_for_tests(base_scroll + (index as f32 * 48.0));
        let frame_started = Instant::now();
        let hover_clear_started = Instant::now();
        storybook.clear_document_hover_state();
        hover_clear_times.push(hover_clear_started.elapsed());
        let render_started = Instant::now();
        let _canvas = storybook.render_canvas_for_tests(FRAME_WIDTH, FRAME_HEIGHT);
        render_times.push(render_started.elapsed());
        frame_times.push(frame_started.elapsed());
    }
    let elapsed = started.elapsed();

    assert!(
        elapsed <= WINDOW_SCROLL_HOVER_BUDGET,
        "{WINDOW_SCROLL_FRAME_COUNT} interactive loaded diagram scroll+hover frames took {elapsed:?}, frames {frame_times:?}, hover_clear {hover_clear_times:?}, render {render_times:?}, budget {WINDOW_SCROLL_HOVER_BUDGET:?}"
    );
    Ok(())
}

#[test]
#[ignore = "release-only performance gate"]
fn interactive_window_loaded_diagram_hover_resolution_stays_inside_budget()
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
    let preview_area =
        crate::layout::StorybookPreviewArea::for_window(FRAME_WIDTH, FRAME_HEIGHT, 0.0);
    storybook.scroll_y_for_tests(base_scroll);
    let _canvas = storybook.render_canvas_for_tests(FRAME_WIDTH, FRAME_HEIGHT);

    let mut hover_times = Vec::new();
    let started = Instant::now();
    for index in 0..WINDOW_SCROLL_FRAME_COUNT {
        let hover_started = Instant::now();
        storybook.update_document_hover_for_canvas_point(
            preview_area.x.saturating_add(260 + index * 8) as f32,
            preview_area.y.saturating_add(220 + index * 4) as f32,
            FRAME_WIDTH,
            FRAME_HEIGHT,
        );
        hover_times.push(hover_started.elapsed());
    }
    let elapsed = started.elapsed();

    assert!(
        elapsed <= WINDOW_HOVER_RESOLUTION_BUDGET,
        "{WINDOW_SCROLL_FRAME_COUNT} interactive loaded diagram hover resolutions took {elapsed:?}, hover {hover_times:?}, budget {WINDOW_HOVER_RESOLUTION_BUDGET:?}"
    );
    Ok(())
}
