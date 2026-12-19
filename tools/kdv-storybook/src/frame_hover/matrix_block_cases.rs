use super::canvas_support::{
    foreground_ink_retention_ratio, preview_diff_bounds, preview_hover_diff_by_expected_rect,
    scene_target_preview_bounds,
};
use super::scene_support::{HoverHitIndex, render, visible_node_hit_containing_with_index};
use crate::preview::PreviewScene;

pub(super) struct HoverMatrixCase {
    label: &'static str,
    needle: &'static str,
}

pub(super) fn hover_cases() -> [HoverMatrixCase; 7] {
    [
        case(
            "paragraph",
            "This fixture exercises core Markdown rendering",
        ),
        case("list", "Nested item 2-1"),
        case("task", "Pending task"),
        case("code", "println!(\"Hello, KatanA!\");"),
        case("table", "Markdown"),
        case("blockquote", "This is a blockquote."),
        case(
            "alert",
            "Highlights information that users should take into account",
        ),
    ]
}

const fn case(label: &'static str, needle: &'static str) -> HoverMatrixCase {
    HoverMatrixCase { label, needle }
}

pub(super) fn assert_hover_case(
    path: &str,
    scene: &PreviewScene,
    hit_index: &HoverHitIndex,
    case: HoverMatrixCase,
) -> Result<(), Box<dyn std::error::Error>> {
    let (hit, scroll_y) = visible_node_hit_containing_with_index(scene, hit_index, case.needle)?;
    let normal = render(path, scene, None, scroll_y);
    let hovered = render(path, scene, Some(hit.node_id.as_str()), scroll_y);
    let target_bounds = scene_target_preview_bounds(scene, &hit, scroll_y, &normal);
    let (inside, outside) = preview_hover_diff_by_expected_rect(&normal, &hovered, target_bounds);
    let diff_bounds = preview_diff_bounds(&normal, &hovered);
    if inside == 0 && case.label == "blockquote" {
        let retention = foreground_ink_retention_ratio(&normal, &hovered, target_bounds);
        assert!(
            retention >= 90,
            "blockquote hover must not obscure content when its quote background already matches hover surface: retention={} node_id={} hit={:?} bounds={:?} diff={:?}",
            retention,
            hit.node_id.as_str(),
            hit.rect,
            target_bounds,
            diff_bounds
        );
        return Ok(());
    }
    assert!(
        inside > 0,
        "hover case={} produced no diff inside target row node_id={} hit={:?} bounds={:?} diff={:?}",
        case.label,
        hit.node_id.as_str(),
        hit.rect,
        target_bounds,
        diff_bounds
    );
    assert_eq!(
        0,
        outside,
        "hover case={} changed pixels outside target row outside={} bounds={:?} hit={:?} diff={:?} scroll={} scene_target={:?}",
        case.label,
        outside,
        target_bounds,
        hit.rect,
        diff_bounds,
        scroll_y,
        scene
            .target_for_node_id(hit.node_id.as_str())
            .map(|target| target.rect)
    );
    Ok(())
}
