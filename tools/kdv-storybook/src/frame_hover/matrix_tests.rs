use std::io;

const FRAME_WIDTH: usize = 1280;
const FRAME_HEIGHT: usize = 720;
const PREVIEW_HEIGHT: f32 = 600.0;

#[path = "matrix_block_cases.rs"]
mod block_cases;
#[path = "matrix_canvas_support.rs"]
mod canvas_support;
use block_cases::{assert_hover_case, hover_cases};
#[path = "matrix_scene_support.rs"]
mod scene_support;

use canvas_support::{
    foreground_ink_retention_ratio, node_hit_block_row_preview_bounds, preview_diff_bounds,
    preview_hover_diff_by_expected_rect,
};
use scene_support::{
    HoverHitIndex, build_scene, render, text_node_ids_containing,
    visible_node_hit_containing_with_index,
};

#[test]
fn hover_highlight_covers_common_markdown_block_kinds() -> Result<(), Box<dyn std::error::Error>> {
    let path = "katana/sample_basic.md";
    let scene = build_scene(path)?;
    let hit_index = HoverHitIndex::new(&scene);
    for case in hover_cases() {
        assert_hover_case(path, &scene, &hit_index, case)?;
    }
    Ok(())
}

#[test]
fn hover_node_hit_stays_aligned_with_viewer_target_rect() -> Result<(), Box<dyn std::error::Error>>
{
    let scene = build_scene("katana/sample.md")?;
    let hit_index = HoverHitIndex::new(&scene);
    let mut failures = Vec::new();
    for needle in [
        "KatanA Rendering Regression Test",
        "This document is a comprehensive sample",
        "5.5 Short + Long + Short Columns",
        "Nested item 2-1",
    ] {
        let (hit, _) = visible_node_hit_containing_with_index(&scene, &hit_index, needle)?;
        let Some(target) = scene.target_for_node_id(hit.node_id.as_str()) else {
            failures.push(format!(
                "needle={needle:?} node_id={} has no viewer target matching_ids={:?}",
                hit.node_id.as_str(),
                text_node_ids_containing(scene.tree.root(), needle)
            ));
            continue;
        };
        let target_y = target.rect.y.round() as isize;
        let target_height = target.rect.height.round() as isize;
        let hit_y = hit.rect.y as isize;
        let hit_height = hit.rect.height as isize;
        let target_bottom = target_y + target_height;
        let hit_bottom = hit_y + hit_height;
        let inside_target = hit_y >= target_y.saturating_sub(1) && hit_bottom <= target_bottom + 1;
        if !inside_target {
            failures.push(format!(
                "needle={needle:?} node_id={} target_y={} hit_y={} dy={} target_height={} hit_height={} target_bottom={} hit_bottom={}",
                hit.node_id.as_str(), target_y, hit_y, hit_y - target_y, target_height,
                hit_height, target_bottom, hit_bottom
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "KDV viewer targets and KUC node hits drifted:\n{}",
        failures.join("\n")
    );
    Ok(())
}

#[test]
fn hover_highlight_keeps_column_content_visible() -> Result<(), Box<dyn std::error::Error>> {
    let path = "katana/sample.md";
    let scene = build_scene(path)?;
    let hit_index = HoverHitIndex::new(&scene);
    let (hit, scroll_y) = visible_node_hit_containing_with_index(
        &scene,
        &hit_index,
        "5.5 Short + Long + Short Columns",
    )?;
    let normal = render(path, &scene, None, scroll_y);
    let hovered = render(path, &scene, Some(hit.node_id.as_str()), scroll_y);
    let bounds = node_hit_block_row_preview_bounds(&hit, scroll_y, &normal);
    let retention = foreground_ink_retention_ratio(&normal, &hovered, bounds);
    assert!(
        retention >= 90,
        "hover highlight must not obscure column content: node_id={} retention={} bounds={:?} hit={:?}",
        hit.node_id.as_str(),
        retention,
        bounds,
        hit.rect
    );
    Ok(())
}

#[test]
fn hover_highlight_for_column_block_stays_inside_kuc_hit_rect()
-> Result<(), Box<dyn std::error::Error>> {
    let path = "katana/sample.md";
    let scene = build_scene(path)?;
    let hit_index = HoverHitIndex::new(&scene);
    let (hit, scroll_y) = visible_node_hit_containing_with_index(
        &scene,
        &hit_index,
        "5.5 Short + Long + Short Columns",
    )?;
    let target = scene
        .target_for_node_id(hit.node_id.as_str())
        .ok_or_else(|| io::Error::other("missing scene target for column hover hit"))?;
    let normal = render(path, &scene, None, scroll_y);
    let hovered = render(path, &scene, Some(hit.node_id.as_str()), scroll_y);
    let target_bounds = node_hit_block_row_preview_bounds(&hit, scroll_y, &normal);
    let (inside, outside) = preview_hover_diff_by_expected_rect(&normal, &hovered, target_bounds);
    let diff_bounds = preview_diff_bounds(&normal, &hovered);
    assert!(
        inside > 0,
        "column hover produced no diff inside KUC hit rect: node_id={} hit={:?} bounds={:?} diff={:?}",
        hit.node_id.as_str(),
        hit.rect,
        target_bounds,
        diff_bounds
    );
    assert_eq!(
        0,
        outside,
        "column hover changed pixels outside KUC hit rect: node_id={} outside={} hit={:?} scene_target={:?} bounds={:?} diff={:?}",
        hit.node_id.as_str(),
        outside,
        hit.rect,
        target.rect,
        target_bounds,
        diff_bounds
    );
    Ok(())
}
