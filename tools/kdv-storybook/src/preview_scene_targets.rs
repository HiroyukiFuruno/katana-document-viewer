use super::{
    ArtifactId, BTreeMap, KucThemeBridge, ThemeSnapshot, UiTree, UiTreeDocumentTypography,
    UiTreeHitRect, UiTreeNodeHit, UiTreeRenderArea, ViewerNodeKind, ViewerNodePlan, ViewerRect,
    ViewerTarget,
};
pub fn viewer_targets(
    plan: &ViewerNodePlan,
    tree: &UiTree,
    theme: &ThemeSnapshot,
    width: f32,
    height: f32,
    document_typography: UiTreeDocumentTypography,
) -> Result<Vec<ViewerTarget>, String> {
    let rendered_hits = rendered_node_hits(tree, theme, width, height, document_typography);
    let rendered_rects = rendered_node_rects(&rendered_hits);
    let semantic_rects = rendered_semantic_rects(&rendered_hits);
    let mut targets = plan
        .nodes
        .iter()
        .map(|node| ViewerTarget {
            node_id: node.node_id.clone(),
            source: node.source.clone(),
            artifact_id: node
                .artifact_id
                .clone()
                .unwrap_or_else(|| ArtifactId(format!("node:{}", node.node_id.0))),
            rect: semantic_rects
                .get(node.node_id.0.as_str())
                .or_else(|| rendered_rects.get(node.node_id.0.as_str()))
                .copied()
                .unwrap_or(node.rect),
        })
        .collect::<Vec<_>>();
    append_semantic_alias_targets(&mut targets, &rendered_hits);
    Ok(targets)
}

pub fn scroll_redraw_sensitive_rects(
    plan: &ViewerNodePlan,
    targets: &[ViewerTarget],
) -> Vec<ViewerRect> {
    let rendered_rects = targets
        .iter()
        .map(|target| (target.node_id.0.as_str(), target.rect))
        .collect::<BTreeMap<_, _>>();
    plan.nodes
        .iter()
        .filter(|node| sensitive_scroll_redraw_kind(&node.kind, node.rect.height))
        .map(|node| {
            rendered_rects
                .get(node.node_id.0.as_str())
                .copied()
                .unwrap_or(node.rect)
        })
        .collect()
}

pub(super) fn sensitive_scroll_redraw_kind(kind: &ViewerNodeKind, height: f32) -> bool {
    matches!(kind, ViewerNodeKind::Table)
        || (matches!(
            kind,
            ViewerNodeKind::Paragraph
                | ViewerNodeKind::List
                | ViewerNodeKind::Html { .. }
                | ViewerNodeKind::Alert { .. }
        ) && height >= 96.0)
}

pub(crate) fn scroll_redraw_diagram_boundary_rects(
    plan: &ViewerNodePlan,
    targets: &[ViewerTarget],
) -> Vec<ViewerRect> {
    plan.nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| matches!(node.kind, ViewerNodeKind::Diagram { .. }))
        .filter_map(|(index, _)| {
            let diagram = targets.get(index)?.rect;
            let boundary = targets[..index]
                .iter()
                .rev()
                .find(|target| target.rect.height > 0.0 && target.rect.y <= diagram.y)
                .map_or(diagram, |target| target.rect);
            Some(ViewerRect {
                x: diagram.x,
                y: boundary.y,
                width: diagram.width,
                height: (diagram.y + diagram.height - boundary.y).max(diagram.height),
            })
        })
        .collect()
}

pub(super) fn scroll_redraw_band_y_for_diagram_boundaries(
    boundaries: &[ViewerRect],
    current_scroll_y: f32,
    viewport_height: usize,
    default_band_y: usize,
) -> usize {
    let current_scroll_y = current_scroll_y.round().max(0.0);
    let band_top = current_scroll_y + default_band_y as f32;
    let band_bottom = current_scroll_y + viewport_height as f32;
    boundaries
        .iter()
        .filter(|rect| rect.y < band_bottom && rect.y + rect.height > band_top)
        .filter_map(|rect| {
            let local_y = rect.y - current_scroll_y;
            (local_y >= 0.0 && local_y.is_finite()).then_some(local_y.floor() as usize)
        })
        .fold(default_band_y, usize::min)
}

fn rendered_node_hits(
    tree: &UiTree,
    theme: &ThemeSnapshot,
    width: f32,
    height: f32,
    document_typography: UiTreeDocumentTypography,
) -> Vec<UiTreeNodeHit> {
    KucThemeBridge::document_host_with_typography(theme.clone(), document_typography)
        .document_node_hits(
            tree.root(),
            UiTreeRenderArea {
                x: 0,
                y: 0,
                width: width.ceil().max(1.0) as usize,
                height: height.ceil().max(1.0) as usize,
                scroll_y: 0.0,
            },
        )
}

fn rendered_node_rects(hits: &[UiTreeNodeHit]) -> BTreeMap<String, ViewerRect> {
    hits.iter()
        .map(|hit| (hit.node_id.as_str().to_string(), viewer_rect(hit.rect)))
        .collect()
}

fn rendered_semantic_rects(hits: &[UiTreeNodeHit]) -> BTreeMap<String, ViewerRect> {
    let mut rects = BTreeMap::<String, ViewerRect>::new();
    for hit in hits {
        let Some(semantic_node_id) = &hit.semantic_node_id else {
            continue;
        };
        let rect = viewer_rect(hit.rect);
        rects
            .entry(semantic_node_id.as_str().to_string())
            .and_modify(|current| *current = union_rect(*current, rect))
            .or_insert(rect);
    }
    rects
}

fn append_semantic_alias_targets(targets: &mut Vec<ViewerTarget>, hits: &[UiTreeNodeHit]) {
    let mut by_node_id = targets
        .iter()
        .cloned()
        .map(|target| (target.node_id.0.clone(), target))
        .collect::<BTreeMap<_, _>>();
    for hit in hits {
        let Some(semantic_node_id) = &hit.semantic_node_id else {
            continue;
        };
        let semantic_node_id = semantic_node_id.as_str();
        let hit_node_id = hit.node_id.as_str();
        if semantic_node_id == hit_node_id || by_node_id.contains_key(hit_node_id) {
            continue;
        }
        let Some(source_target) = by_node_id.get(semantic_node_id) else {
            continue;
        };
        let mut target = source_target.clone();
        target.node_id.0 = hit_node_id.to_string();
        target.rect = viewer_rect(hit.rect);
        by_node_id.insert(hit_node_id.to_string(), target.clone());
        targets.push(target);
    }
}

fn viewer_rect(rect: UiTreeHitRect) -> ViewerRect {
    ViewerRect {
        x: rect.x as f32,
        y: rect.y as f32,
        width: rect.width as f32,
        height: rect.height as f32,
    }
}

fn union_rect(left: ViewerRect, right: ViewerRect) -> ViewerRect {
    let min_x = left.x.min(right.x);
    let min_y = left.y.min(right.y);
    let max_x = (left.x + left.width).max(right.x + right.width);
    let max_y = (left.y + left.height).max(right.y + right.height);
    ViewerRect {
        x: min_x,
        y: min_y,
        width: max_x - min_x,
        height: max_y - min_y,
    }
}
