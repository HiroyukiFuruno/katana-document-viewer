use super::{
    DiagramBboxWindow, GANTT_BOTTOM_ROWS, GANTT_WINDOW, KATANA_SAMPLE_DIAGRAMS_CROP_REFERENCE,
    KATANA_SAMPLE_DIAGRAMS_TALL_REFERENCE, LocalDiagramBbox, LocalDiagramMetrics, PreviewCrop,
    within_percent,
};

#[test]
fn storybook_sample_diagrams_local_svg_metrics_match_katana_reference()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(KATANA_SAMPLE_DIAGRAMS_CROP_REFERENCE)?;
    let candidate =
        PreviewCrop::render_storybook_top_score_crop("katana/sample_diagrams.md", true)?;
    let reference_metrics = LocalDiagramMetrics::collect(&reference)?;
    let candidate_metrics = LocalDiagramMetrics::collect(&candidate)?;

    assert!(
        within_percent(
            candidate_metrics.foreground_pixels,
            reference_metrics.foreground_pixels,
            85,
            115
        ),
        "storybook diagram foreground density diverges from KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    assert!(
        within_percent(
            candidate_metrics.edge_pixels,
            reference_metrics.edge_pixels,
            85,
            125
        ),
        "storybook diagram edge detail is too low relative to KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    assert!(
        within_percent(
            candidate_metrics.mid_tone_pixels,
            reference_metrics.mid_tone_pixels,
            85,
            125
        ),
        "storybook diagram anti-aliased mid-tone detail is too low relative to KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    assert!(
        within_percent(
            candidate_metrics.bbox_width,
            reference_metrics.bbox_width,
            95,
            105
        ),
        "storybook diagram width diverges from KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    assert!(
        within_percent(
            candidate_metrics.bbox_height,
            reference_metrics.bbox_height,
            95,
            105
        ),
        "storybook diagram height diverges from KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    Ok(())
}
#[test]
fn storybook_sample_diagrams_first_flowchart_bbox_matches_katana_reference()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(KATANA_SAMPLE_DIAGRAMS_CROP_REFERENCE)?;
    let candidate =
        PreviewCrop::render_storybook_top_score_crop("katana/sample_diagrams.md", true)?;
    let reference_metrics = LocalDiagramBbox::collect(&reference, 300..800, 250)?;
    let candidate_metrics = LocalDiagramBbox::collect(&candidate, 300..800, 250)?;

    assert!(
        candidate_metrics.min_x.abs_diff(reference_metrics.min_x) <= 2
            && candidate_metrics
                .center_x_twice()
                .abs_diff(reference_metrics.center_x_twice())
                <= 4
            && candidate_metrics.min_y.abs_diff(reference_metrics.min_y) <= 6
            && within_percent(candidate_metrics.width, reference_metrics.width, 96, 104)
            && within_percent(candidate_metrics.height, reference_metrics.height, 96, 104),
        "storybook first flowchart bbox diverges from KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    Ok(())
}
#[test]
fn storybook_sample_diagrams_major_diagram_bboxes_match_katana_reference()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(KATANA_SAMPLE_DIAGRAMS_CROP_REFERENCE)?;
    let candidate =
        PreviewCrop::render_storybook_top_score_crop("katana/sample_diagrams.md", true)?;
    #[cfg(not(target_os = "linux"))]
    let windows = [
        DiagramBboxWindow::new("flowchart", 300, 850, 250),
        DiagramBboxWindow::new("sequence", 900, 1_300, 250),
        DiagramBboxWindow::new("class", 1_350, 1_880, 250),
        DiagramBboxWindow::new("state", 1_900, 2_390, 250),
    ];
    #[cfg(target_os = "linux")]
    let windows = [
        DiagramBboxWindow::new("flowchart", 300, 840, 250),
        DiagramBboxWindow::new("sequence", 850, 1_270, 250),
        DiagramBboxWindow::new("class", 1_300, 1_850, 250),
        DiagramBboxWindow::new("state", 1_850, 2_345, 250),
    ];
    let mut mismatches = Vec::new();
    let mut summaries = Vec::new();

    for window in windows {
        let reference_metrics = LocalDiagramBbox::collect(
            &reference,
            window.start_y..window.end_y,
            window.min_x_limit,
        )?;
        let candidate_metrics = LocalDiagramBbox::collect(
            &candidate,
            window.start_y..window.end_y,
            window.min_x_limit,
        )?;
        summaries.push(format!(
            "{} reference={reference_metrics:?} candidate={candidate_metrics:?}",
            window.label
        ));
        if candidate_metrics.min_x.abs_diff(reference_metrics.min_x) > 2
            || candidate_metrics
                .center_x_twice()
                .abs_diff(reference_metrics.center_x_twice())
                > 4
            || candidate_metrics.min_y.abs_diff(reference_metrics.min_y) > 6
            || !within_percent(candidate_metrics.width, reference_metrics.width, 96, 104)
            || !within_percent(candidate_metrics.height, reference_metrics.height, 96, 104)
        {
            mismatches.push(format!(
                "{} reference={reference_metrics:?} candidate={candidate_metrics:?}",
                window.label
            ));
        }
    }

    assert!(
        mismatches.is_empty(),
        "storybook major diagram bboxes diverge from KatanA reference: mismatches={}; all={}",
        mismatches.join("; "),
        summaries.join("; ")
    );
    Ok(())
}
#[test]
fn diagram_bbox_detects_dark_fill_and_position_changes() -> Result<(), Box<dyn std::error::Error>> {
    let make_crop = |left: usize, right: usize, top: usize| {
        let mut rgba = vec![30; 80 * 50 * 4];
        for pixel in rgba.as_chunks_mut::<4>().0 {
            pixel[3] = 255;
        }
        for y in top..top + 20 {
            for x in left..right {
                let offset = (y * 80 + x) * 4;
                rgba[offset..offset + 3].fill(45);
            }
        }
        PreviewCrop {
            width: 80,
            height: 50,
            rgba,
        }
    };
    let reference = LocalDiagramBbox::collect(&make_crop(20, 60, 10), 0..50, 0)?;
    let shifted = LocalDiagramBbox::collect(&make_crop(24, 64, 10), 0..50, 0)?;
    let shifted_down = LocalDiagramBbox::collect(&make_crop(20, 60, 17), 0..50, 0)?;
    let clipped = LocalDiagramBbox::collect(&make_crop(20, 50, 10), 0..50, 0)?;
    assert_eq!((reference.min_x, reference.width), (20, 40));
    assert!(shifted.min_x.abs_diff(reference.min_x) > 2);
    assert!(shifted_down.min_y.abs_diff(reference.min_y) > 6);
    assert!(!within_percent(clipped.width, reference.width, 96, 104));
    Ok(())
}
#[test]
fn gantt_reference_window_rejects_a_missing_chart() -> Result<(), Box<dyn std::error::Error>> {
    let mut crop = PreviewCrop::load(KATANA_SAMPLE_DIAGRAMS_TALL_REFERENCE)?;
    let reference = LocalDiagramBbox::collect_with_min_row_pixels(&crop, GANTT_WINDOW, 250, 100)?;
    assert!(reference.max_y >= GANTT_BOTTOM_ROWS.start);
    for y in GANTT_WINDOW {
        for x in 250..crop.width {
            let offset = (y * crop.width + x) * 4;
            crop.rgba[offset..offset + 3].fill(0);
        }
    }
    assert!(LocalDiagramBbox::collect_with_min_row_pixels(&crop, GANTT_WINDOW, 250, 100).is_err());
    Ok(())
}
