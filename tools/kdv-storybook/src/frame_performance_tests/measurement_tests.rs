use super::*;

pub(super) fn write_scroll_performance_artifact(
    sample: &ScrollPerformanceSample,
) -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::var_os(SCROLL_PERFORMANCE_ARTIFACT_ENV)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_SCROLL_PERFORMANCE_ARTIFACT));
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut text = String::new();
    writeln!(text, "scenario=large_loaded_diagram_wheel_present")?;
    writeln!(text, "fixture={}", sample.fixture_label)?;
    writeln!(text, "window_width={LARGE_FRAME_WIDTH}")?;
    writeln!(text, "window_height={LARGE_FRAME_HEIGHT}")?;
    writeln!(text, "scale=2.0")?;
    writeln!(text, "frame_count={WINDOW_SCROLL_FRAME_COUNT}")?;
    writeln!(text, "budget_ms={}", duration_ms(WINDOW_SCROLL_BUDGET))?;
    writeln!(text, "elapsed_ms={}", duration_ms(sample.elapsed))?;
    writeln!(
        text,
        "max_frame_ms={}",
        duration_ms(max_duration(&sample.frame_times))
    )?;
    writeln!(
        text,
        "max_render_ms={}",
        duration_ms(max_duration(&sample.render_times))
    )?;
    writeln!(
        text,
        "max_present_ms={}",
        duration_ms(max_duration(&sample.present_times))
    )?;
    writeln!(
        text,
        "max_apply_ms={}",
        duration_ms(max_duration(&sample.apply_times))
    )?;
    writeln!(
        text,
        "max_ensure_presented_ms={}",
        duration_ms(max_duration(&sample.ensure_times))
    )?;
    writeln!(
        text,
        "max_redraw_band_ms={}",
        duration_ms(max_duration(&sample.redraw_times))
    )?;
    writeln!(
        text,
        "max_update_presented_ms={}",
        duration_ms(max_duration(&sample.update_times))
    )?;
    writeln!(
        text,
        "max_asset_defer_ms={}",
        duration_ms(max_duration(&sample.asset_times))
    )?;
    writeln!(
        text,
        "full_preview_redraw_fallback_count={}",
        sample.full_preview_redraw_fallback_count
    )?;
    std::fs::write(path, text)?;
    Ok(())
}

pub(super) fn max_duration(values: &[Duration]) -> Duration {
    values.iter().copied().max().unwrap_or(Duration::ZERO)
}

pub(super) fn duration_ms(duration: Duration) -> String {
    format!("{:.3}", duration.as_secs_f64() * 1000.0)
}
