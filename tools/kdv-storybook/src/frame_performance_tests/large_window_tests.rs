use super::*;

pub(super) fn large_window_loaded_diagram_wheel_performance_sample()
-> Result<ScrollPerformanceSample, Box<dyn std::error::Error>> {
    let fixture = StorybookFixture {
        label: SCROLL_PERFORMANCE_DIAGRAM_FIXTURE.to_string(),
        path: fixture_path(SCROLL_PERFORMANCE_DIAGRAM_FIXTURE),
    };
    let fixture_label = fixture.label.clone();
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        FixtureCatalog {
            fixtures: vec![fixture],
        },
        PreviewBuilder::default(),
    );
    storybook.update_scene_for_tests(LARGE_FRAME_WIDTH, LARGE_FRAME_HEIGHT)?;
    storybook.wait_loaded_asset_scene_for_tests(LARGE_FRAME_WIDTH, LARGE_FRAME_HEIGHT)?;
    let max_scroll = storybook
        .scene_for_tests()
        .map(|scene| (scene.content_height - PREVIEW_HEIGHT).max(0.0))
        .unwrap_or(0.0);
    let base_scroll = max_scroll.min(1_800.0);
    storybook.scroll_y_for_tests(base_scroll);
    storybook.render_cached_scroll_canvas_scaled_for_tests(
        LARGE_FRAME_WIDTH,
        LARGE_FRAME_HEIGHT,
        2.0,
    )?;

    let mut frame_times = Vec::new();
    let mut render_times = Vec::new();
    let mut present_times = Vec::new();
    let mut apply_times = Vec::new();
    let mut ensure_times = Vec::new();
    let mut redraw_times = Vec::new();
    let mut update_times = Vec::new();
    let mut asset_times = Vec::new();
    let mut full_preview_redraw_fallback_count = 0;
    let started = Instant::now();
    for _ in 0..WINDOW_SCROLL_FRAME_COUNT {
        let frame_started = Instant::now();
        let render_started = Instant::now();
        let phases = storybook.render_wheel_scroll_cached_frame_phase_times_for_tests(
            -1.0,
            LARGE_FRAME_WIDTH,
            LARGE_FRAME_HEIGHT,
            2.0,
        )?;
        if phases.full_preview_redraw_fallback {
            full_preview_redraw_fallback_count += 1;
        }
        apply_times.push(phases.apply);
        ensure_times.push(phases.ensure_presented);
        redraw_times.push(phases.redraw_band);
        update_times.push(phases.update_presented);
        asset_times.push(phases.asset_defer);
        render_times.push(render_started.elapsed());
        let present_started = Instant::now();
        let presented =
            storybook.present_cached_frame_for_tests(LARGE_FRAME_WIDTH, LARGE_FRAME_HEIGHT)?;
        if presented.pixels().is_empty() {
            return Err("presented large wheel scroll frame is empty".into());
        }
        present_times.push(present_started.elapsed());
        frame_times.push(frame_started.elapsed());
    }
    let elapsed = started.elapsed();

    Ok(ScrollPerformanceSample {
        fixture_label,
        elapsed,
        frame_times,
        render_times,
        present_times,
        apply_times,
        ensure_times,
        redraw_times,
        update_times,
        asset_times,
        full_preview_redraw_fallback_count,
    })
}

pub(super) fn assert_large_window_loaded_diagram_scroll_performance(
    sample: &ScrollPerformanceSample,
) {
    assert!(
        sample.elapsed <= WINDOW_SCROLL_BUDGET,
        "{WINDOW_SCROLL_FRAME_COUNT} interactive large window loaded diagram wheel+present frames took {:?}, frames {:?}, render {:?}, apply {:?}, ensure {:?}, redraw {:?}, update {:?}, asset {:?}, present {:?}, full redraw fallbacks {}, budget {WINDOW_SCROLL_BUDGET:?}",
        sample.elapsed,
        sample.frame_times,
        sample.render_times,
        sample.apply_times,
        sample.ensure_times,
        sample.redraw_times,
        sample.update_times,
        sample.asset_times,
        sample.present_times,
        sample.full_preview_redraw_fallback_count,
    );
    assert_eq!(
        SCROLL_PERFORMANCE_MAX_FULL_REDRAW_FALLBACKS, sample.full_preview_redraw_fallback_count,
        "large loaded diagram wheel scroll must keep the presented-band path and avoid full preview redraw fallback"
    );
}
