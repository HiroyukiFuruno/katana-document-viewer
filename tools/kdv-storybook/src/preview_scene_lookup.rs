use super::{BTreeMap, ViewerNodeKind, ViewerNodePlan, ViewerTarget};
pub fn viewer_target_lookup(targets: &[ViewerTarget]) -> BTreeMap<String, usize> {
    targets
        .iter()
        .enumerate()
        .map(|(index, target)| (target.node_id.0.clone(), index))
        .collect()
}

pub fn viewer_internal_anchor_lookup(
    plan: &ViewerNodePlan,
    targets: &[ViewerTarget],
) -> BTreeMap<String, usize> {
    let target_indexes = targets
        .iter()
        .enumerate()
        .map(|(index, target)| (target.node_id.0.as_str(), index))
        .collect::<BTreeMap<_, _>>();
    let mut lookup = BTreeMap::new();
    for node in &plan.nodes {
        let Some(index) = target_indexes.get(node.node_id.0.as_str()).copied() else {
            continue;
        };
        if let ViewerNodeKind::FootnoteDefinition { label } = &node.kind {
            lookup.insert(format!("fn-{label}"), index);
        }
        for span in &node.spans {
            if let Some(label) = span.link_target.strip_prefix("#fn-") {
                lookup.entry(format!("fnref-{label}")).or_insert(index);
            }
        }
    }
    lookup
}
