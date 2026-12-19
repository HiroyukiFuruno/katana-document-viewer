use super::{
    CROP_HEIGHT, KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT, KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH,
    KATANA_PREVIEW_CROP_REFERENCE, KATANA_SAMPLE_DIAGRAMS_CROP_REFERENCE, LocalBadgeMetrics,
    LocalTextMetrics, PreviewCrop, sample_badge_targets, within_percent, workspace_root,
};

#[test]
fn storybook_centered_html_section_advances_match_current_katana()
-> Result<(), Box<dyn std::error::Error>> {
    use sha2::{Digest, Sha256};

    let root = workspace_root()?;
    let (platform, image) = if cfg!(target_os = "linux") {
        ("linux", super::KATANA_PREVIEW_CROP_LINUX_X64_REFERENCE)
    } else if cfg!(target_os = "windows") {
        (
            "yugothic",
            "assets/reference/katana/preview_crops/sample-top-yugothic.png",
        )
    } else {
        ("macos", super::KATANA_PREVIEW_CROP_MACOS_REFERENCE)
    };
    let receipt_path = root.join(format!(
        "assets/reference/katana/preview_crops/sample-top-{platform}-receipt.json"
    ));
    let receipt: serde_json::Value = serde_json::from_slice(&std::fs::read(receipt_path)?)?;
    let reference = std::fs::read(root.join(image))?;
    assert_eq!(
        Sha256::digest(&reference)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>(),
        receipt["sha256"].as_str().ok_or("missing reference hash")?
    );
    assert_eq!(receipt["viewport"], serde_json::json!([1187, 2225]));
    let scene =
        PreviewCrop::render_score_scene_for_viewport("katana/sample.md", 1187, 2225, false)?;
    let heading_y = |prefix: &str| -> Result<f64, Box<dyn std::error::Error>> {
        scene
            .targets
            .iter()
            .find(|target| target.source.raw.text.starts_with(prefix))
            .map(|target| f64::from(target.rect.y))
            .ok_or_else(|| format!("missing heading: {prefix}").into())
    };
    for (first, second) in [
        ("1.1", "1.2"),
        ("1.3", "1.4"),
        ("1.4", "1.5"),
        ("1.5", "1.6"),
    ] {
        let first_y = heading_y(&format!("### {first} "))?;
        let second_y = heading_y(&format!("### {second} "))?;
        let reference_first = receipt["heading_anchor_y"][first]
            .as_f64()
            .ok_or("missing first reference anchor")?;
        let reference_second = receipt["heading_anchor_y"][second]
            .as_f64()
            .ok_or("missing second reference anchor")?;
        let actual_advance = second_y - first_y;
        let reference_advance = reference_second - reference_first;
        assert!(
            (actual_advance - reference_advance).abs() <= 0.5,
            "section {first} to {second}: actual advance {actual_advance}, reference {reference_advance}"
        );
    }
    Ok(())
}
#[test]
fn storybook_sample_badge_rows_match_katana_reference_bands()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(KATANA_PREVIEW_CROP_REFERENCE)?;
    let candidate = PreviewCrop::render_storybook_top_score_crop("katana/sample.md", false)?;
    let reference_metrics = LocalBadgeMetrics::collect(&reference)?;
    let candidate_metrics = LocalBadgeMetrics::collect(&candidate)?;
    assert_eq!(2, reference_metrics.rows.len());
    assert_eq!(2, candidate_metrics.rows.len());

    for (index, (reference_row, candidate_row)) in reference_metrics
        .rows
        .iter()
        .zip(candidate_metrics.rows.iter())
        .take(2)
        .enumerate()
    {
        let min_y_tolerance = if index == 0 { 1 } else { 2 };
        assert!(
            candidate_row.min_y.abs_diff(reference_row.min_y) <= min_y_tolerance
                && candidate_row.max_y.abs_diff(reference_row.max_y) <= 1
                && within_percent(candidate_row.width(), reference_row.width(), 96, 104)
                && within_percent(candidate_row.height(), reference_row.height(), 94, 106),
            "storybook badge row {index} diverges from KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
        );
    }
    Ok(())
}
#[test]
fn storybook_sample_badge_targets_align_with_katana_reference_bands()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(KATANA_PREVIEW_CROP_REFERENCE)?;
    let reference_metrics = LocalBadgeMetrics::collect(&reference)?;
    let scene = PreviewCrop::render_score_scene_for_viewport(
        "katana/sample.md",
        KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH,
        KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT,
        false,
    )?;
    let badge_targets = sample_badge_targets(&scene);

    assert!(
        badge_targets.len() >= 2,
        "storybook sample must expose badge rows as KUC semantic targets: {badge_targets:?}"
    );
    let mut mismatches = Vec::new();
    for (index, (reference_row, target)) in reference_metrics
        .rows
        .iter()
        .zip(badge_targets.iter())
        .take(2)
        .enumerate()
    {
        let crop_scale = CROP_HEIGHT as f32 / KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT as f32;
        let center_inset = (28.0 - 20.0) / 2.0;
        let expected_top_logical = (reference_row.min_y as f32 / crop_scale - center_inset).floor();
        let expected_bottom_logical =
            ((reference_row.max_y + 1) as f32 / crop_scale + center_inset).ceil();
        let expected_top = (expected_top_logical * crop_scale).floor() as usize;
        let expected_bottom = (expected_bottom_logical * crop_scale).ceil() as usize;
        let actual_top = (target.rect.y * crop_scale).floor().max(0.0) as usize;
        let actual_bottom = ((target.rect.y + target.rect.height) * crop_scale)
            .ceil()
            .max(0.0) as usize;
        if actual_top.abs_diff(expected_top) > 2 || actual_bottom.abs_diff(expected_bottom) > 2 {
            mismatches.push(format!(
                "index={index} expected_top={expected_top} actual_top={actual_top} expected_bottom={expected_bottom} actual_bottom={actual_bottom} reference_row={reference_row:?} target={target:?}"
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "storybook badge target y-positions diverge from KatanA reference: {}",
        mismatches.join("; ")
    );
    Ok(())
}
#[test]
fn storybook_sample_diagrams_dark_top_text_metrics_match_katana_reference()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(KATANA_SAMPLE_DIAGRAMS_CROP_REFERENCE)?;
    let candidate =
        PreviewCrop::render_storybook_top_score_crop("katana/sample_diagrams.md", true)?;
    let reference_metrics = LocalTextMetrics::collect_dark(&reference)?;
    let candidate_metrics = LocalTextMetrics::collect_dark(&candidate)?;

    assert!(
        within_percent(
            candidate_metrics.title_height,
            reference_metrics.title_height,
            90,
            115
        ) && within_percent(
            candidate_metrics.title_width,
            reference_metrics.title_width,
            96,
            104
        ),
        "storybook dark sample diagrams title is crushed or too narrow relative to KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    assert!(
        candidate_metrics
            .title_to_body_gap()
            .abs_diff(reference_metrics.title_to_body_gap())
            <= 2,
        "storybook dark sample diagrams title/body spacing diverges from KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    assert!(
        within_percent(
            candidate_metrics.body_first_height,
            reference_metrics.body_first_height,
            90,
            115
        ) && within_percent(
            candidate_metrics.body_first_width,
            reference_metrics.body_first_width,
            96,
            104
        ),
        "storybook dark sample diagrams intro body is crushed or too narrow relative to KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    assert!(
        within_percent(
            candidate_metrics.link_blue_width,
            reference_metrics.link_blue_width,
            95,
            110
        ),
        "storybook dark sample diagrams language link underline width diverges from KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    Ok(())
}
