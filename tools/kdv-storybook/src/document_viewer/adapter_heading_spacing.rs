use super::{ViewerNodeKind, ViewerNodePlan};

pub(super) fn heading_run_offset(
    plan: &ViewerNodePlan,
    index: usize,
    run_end: &mut usize,
    current: f32,
    font_size: f32,
) -> f32 {
    if index < *run_end {
        return current;
    }
    let nodes = &plan.nodes;
    if !matches!(nodes[index].kind, ViewerNodeKind::Heading { .. }) {
        return 0.0;
    }
    *run_end = index
        + nodes[index..]
            .iter()
            .take_while(|n| matches!(n.kind, ViewerNodeKind::Heading { .. }))
            .count();
    let Some(table) = nodes
        .get(*run_end)
        .filter(|n| matches!(n.kind, ViewerNodeKind::Table))
    else {
        return 0.0;
    };
    let last = &nodes[*run_end - 1].rect;
    let available = (table.rect.y - last.y - last.height).max(0.0);
    available.min(font_size * 0.5)
}
