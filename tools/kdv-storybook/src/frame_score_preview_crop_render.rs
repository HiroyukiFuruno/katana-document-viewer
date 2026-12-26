use super::super::frame_surface_dump::{SurfaceDump, SurfaceDumpImage};
use super::super::frame_surface_similarity::SurfaceParityScorer;
use super::{Path, PathBuf, PreviewCrop, UiNode};

pub(super) fn bright_row_counts(
    crop: &PreviewCrop,
    y_range: std::ops::Range<usize>,
    min_x_limit: usize,
) -> Vec<usize> {
    y_range
        .map(|y| {
            (min_x_limit..crop.width)
                .filter(|x| crop.brightness(*x, y) > 54)
                .count()
        })
        .collect()
}
pub(super) fn max_consecutive_rows(rows: impl IntoIterator<Item = usize>) -> usize {
    let mut previous = None;
    let mut current = 0usize;
    let mut max_run = 0usize;
    for row in rows {
        if previous.is_some_and(|previous| row == previous + 1) {
            current += 1;
        } else {
            current = 1;
        }
        previous = Some(row);
        max_run = max_run.max(current);
    }
    max_run
}
pub(super) fn bright_row_profile(
    crop: &PreviewCrop,
    y_range: std::ops::Range<usize>,
    min_x_limit: usize,
) -> Vec<(usize, usize)> {
    y_range
        .step_by(8)
        .map(|y| {
            let count = (min_x_limit..crop.width)
                .filter(|x| crop.brightness(*x, y) > 54)
                .count();
            (y, count)
        })
        .collect()
}
pub(super) fn assert_preview_crop_score(
    reference_path: &str,
    fixture: &str,
    dump_name: &str,
    dark: bool,
    threshold: u8,
) -> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(reference_path)?;
    let candidate = PreviewCrop::render_storybook_top_score_crop(fixture, dark)?;
    let report = SurfaceParityScorer::report_with_dimensions(
        &reference.rgba,
        &candidate.rgba,
        reference.width,
        reference.height,
        candidate.width,
        candidate.height,
    );
    dump_pair(dump_name, &reference, &candidate)?;
    println!(
        "storybook_preview_crop_score fixture={fixture} threshold={threshold} report={report:?}"
    );
    assert!(
        report.score >= threshold,
        "storybook preview crop visual_score is {}/{} for {}; average={} content={} row={} r2c={} c2r={} loss_bands={:?} dimension={} reference={}x{} candidate={}x{}",
        report.score,
        threshold,
        fixture,
        report.average_score,
        report.content_score,
        report.row_score,
        report.reference_to_candidate_row_score,
        report.candidate_to_reference_row_score,
        report.reference_row_loss_bands,
        report.dimension_score,
        reference.width,
        reference.height,
        candidate.width,
        candidate.height
    );
    Ok(())
}
pub(super) fn dump_pair(
    name: &str,
    reference: &PreviewCrop,
    candidate: &PreviewCrop,
) -> std::io::Result<()> {
    let Some(directory) = std::env::var_os("KDV_STORYBOOK_PREVIEW_CROP_DUMP_DIR") else {
        return Ok(());
    };
    SurfaceDump::write_pair(
        Path::new(&directory),
        name,
        SurfaceDumpImage::new(&reference.rgba, reference.width, reference.height),
        SurfaceDumpImage::new(&candidate.rgba, candidate.width, candidate.height),
    )
}
pub(super) fn workspace_root() -> Result<PathBuf, std::io::Error> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .ok_or_else(|| std::io::Error::other("storybook crate must be under workspace tools"))
}
pub(super) fn action_count(node: &UiNode, action: &str) -> usize {
    usize::from(node.props().interaction.value == action)
        + node
            .children()
            .iter()
            .map(|child| action_count(child, action))
            .sum::<usize>()
}
pub(super) fn assert_no_overlay_controls(node: &UiNode, fixture: &str) {
    assert_eq!(
        0,
        action_count(node, "copy-code"),
        "score crop must exclude code copy controls for {fixture}"
    );
    assert_eq!(
        0,
        action_count(node, "copy-source"),
        "score crop must exclude diagram copy controls for {fixture}"
    );
    assert_eq!(
        0,
        action_count(node, "fullscreen"),
        "score crop must exclude diagram fullscreen controls for {fixture}"
    );
    assert_eq!(
        0,
        action_count(node, "zoom-in"),
        "score crop must exclude diagram zoom controls for {fixture}"
    );
    assert_eq!(
        0,
        action_count(node, "reset-view"),
        "score crop must exclude diagram reset controls for {fixture}"
    );
    let mut host_actions = Vec::new();
    collect_host_actions(node, &mut host_actions);
    assert!(
        host_actions
            .iter()
            .all(|action| !action.starts_with("diagram:") && !action.starts_with("code:")),
        "score crop must not include media overlay host actions for {fixture}: {host_actions:?}"
    );
}
pub(super) fn collect_host_actions(node: &UiNode, actions: &mut Vec<String>) {
    actions.extend(
        node.props()
            .common
            .host_actions
            .iter()
            .map(|action| action.action_id.clone()),
    );
    for child in node.children() {
        collect_host_actions(child, actions);
    }
}
pub(super) fn collect_image_surface_nodes(node: &UiNode) -> Vec<&UiNode> {
    let mut nodes = Vec::new();
    collect_image_surface_nodes_into(node, &mut nodes);
    nodes
}
pub(super) fn find_text_node<'a>(node: &'a UiNode, label_fragment: &str) -> Option<&'a UiNode> {
    if node.props().label.contains(label_fragment)
        && node.kind() == katana_ui_core::render_model::UiNodeKind::Text
    {
        return Some(node);
    }
    node.children()
        .iter()
        .find_map(|child| find_text_node(child, label_fragment))
}

pub(super) fn collect_image_surface_nodes_into<'a>(node: &'a UiNode, nodes: &mut Vec<&'a UiNode>) {
    if node.kind() == katana_ui_core::render_model::UiNodeKind::ImageSurface {
        nodes.push(node);
    }
    for child in node.children() {
        collect_image_surface_nodes_into(child, nodes);
    }
}
