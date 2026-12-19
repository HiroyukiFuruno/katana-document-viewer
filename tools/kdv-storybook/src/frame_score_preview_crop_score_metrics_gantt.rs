use super::{
    GANTT_BOTTOM_ROWS, GANTT_WINDOW, KATANA_SAMPLE_DIAGRAMS_TALL_REFERENCE, LocalDiagramBbox,
    PreviewCrop, UiImageSurfaceRenderPlan, bright_row_counts, bright_row_profile,
    collect_image_surface_nodes, dimension_label, image_surface_foreground_bbox, logical_extent,
    max_consecutive_rows, within_percent,
};

#[test]
fn storybook_sample_diagrams_gantt_tail_matches_katana_reference_crop()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(KATANA_SAMPLE_DIAGRAMS_TALL_REFERENCE)?;
    let candidate = PreviewCrop::render_storybook_tall_diagram_crop()?;
    let reference_metrics =
        LocalDiagramBbox::collect_with_min_row_pixels(&reference, GANTT_WINDOW, 250, 100)?;
    let candidate_metrics =
        LocalDiagramBbox::collect_with_min_row_pixels(&candidate, GANTT_WINDOW, 250, 100)?;

    assert!(
        candidate_metrics.max_y + 6 >= reference_metrics.max_y
            && within_percent(candidate_metrics.height, reference_metrics.height, 96, 104),
        "storybook Gantt body tail is clipped relative to KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    Ok(())
}
#[test]
fn storybook_sample_diagrams_gantt_tail_bottom_block_matches_katana_reference()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(KATANA_SAMPLE_DIAGRAMS_TALL_REFERENCE)?;
    let candidate = PreviewCrop::render_storybook_tall_diagram_crop()?;
    let reference_rows = bright_row_counts(&reference, GANTT_BOTTOM_ROWS, 250);
    let candidate_rows = bright_row_counts(&candidate, GANTT_BOTTOM_ROWS, 250);
    let mut mismatches = Vec::new();

    for (row, (reference_count, candidate_count)) in
        reference_rows.iter().zip(candidate_rows.iter()).enumerate()
    {
        if *reference_count >= 300 && *candidate_count * 100 < *reference_count * 80 {
            mismatches.push((row, *reference_count, *candidate_count));
        }
    }
    let max_run = max_consecutive_rows(mismatches.iter().map(|(row, _, _)| *row));

    assert!(
        max_run < 3,
        "storybook Gantt bottom tail rows disappear relative to KatanA reference: mismatches={:?}; max_run={max_run}; reference={reference_rows:?}; candidate={candidate_rows:?}; reference_profile={:?}; candidate_profile={:?}",
        mismatches,
        bright_row_profile(&reference, GANTT_WINDOW, 250),
        bright_row_profile(&candidate, GANTT_WINDOW, 250),
    );
    Ok(())
}
#[test]
fn storybook_sample_diagrams_score_scene_uses_retina_image_surfaces()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = PreviewCrop::render_score_scene("katana/sample_diagrams.md", true)?;
    let plans = UiImageSurfaceRenderPlan::collect_from_tree(&scene.tree);

    assert!(plans.len() >= 5, "diagram image surfaces missing");
    assert!(
        plans.iter().all(|plan| plan.content_scale >= 100),
        "diagram surfaces must keep explicit content scale: {plans:?}"
    );
    for (index, plan) in plans.iter().enumerate() {
        eprintln!(
            "score-image-surface[{index}] physical={}x{} scale={} logical={}x{} node={}x{}",
            plan.width,
            plan.height,
            plan.content_scale,
            logical_extent(plan.width, plan.content_scale),
            logical_extent(plan.height, plan.content_scale),
            dimension_label(
                &collect_image_surface_nodes(scene.tree.root())[index]
                    .props()
                    .common
                    .width
            ),
            dimension_label(
                &collect_image_surface_nodes(scene.tree.root())[index]
                    .props()
                    .common
                    .height
            )
        );
    }
    for (index, node) in collect_image_surface_nodes(scene.tree.root())
        .iter()
        .take(5)
        .enumerate()
    {
        eprintln!(
            "score-image-foreground[{index}] {:?}",
            image_surface_foreground_bbox(node)
        );
    }
    for (index, target) in scene
        .targets
        .iter()
        .filter(|target| target.artifact_id.0.contains(":Svg"))
        .take(16)
        .enumerate()
    {
        eprintln!(
            "score-image-target[{index}] y={} h={} id={}",
            target.rect.y, target.rect.height, target.node_id.0
        );
    }
    Ok(())
}
