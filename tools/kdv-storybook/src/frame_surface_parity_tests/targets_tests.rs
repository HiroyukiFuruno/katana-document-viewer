use super::*;

impl SurfaceParitySupport {
    pub(super) fn target_at(
        scene: &crate::preview::PreviewScene,
        y: usize,
    ) -> Option<TargetSample> {
        let y = y.saturating_sub(VIEWER_SURFACE_PADDING_TOP) as f32;
        scene.targets.iter().find_map(|target| {
            if y < target.rect.y || y > target.rect.y + target.rect.height {
                return None;
            }
            Some(TargetSample {
                node_id: target.node_id.0.clone(),
                artifact_id: target.artifact_id.0.clone(),
                y: target.rect.y.round() as i32,
                height: target.rect.height.round() as i32,
                line: target.source.line_column_range.start.line,
                raw: target.source.raw.text.chars().take(80).collect(),
            })
        })
    }

    pub(super) fn last_target(scene: &crate::preview::PreviewScene) -> Option<TargetSample> {
        scene
            .targets
            .iter()
            .max_by(|left, right| {
                (left.rect.y + left.rect.height).total_cmp(&(right.rect.y + right.rect.height))
            })
            .map(|target| TargetSample {
                node_id: target.node_id.0.clone(),
                artifact_id: target.artifact_id.0.clone(),
                y: target.rect.y.round() as i32,
                height: target.rect.height.round() as i32,
                line: target.source.line_column_range.start.line,
                raw: target.source.raw.text.chars().take(80).collect(),
            })
    }

    pub(super) fn ui_node_sample(
        scene: &crate::preview::PreviewScene,
        node_id: &str,
    ) -> Option<UiNodeSample> {
        Self::find_ui_node(scene.tree.root(), node_id).map(|node| UiNodeSample {
            id: node.id().as_str().to_string(),
            kind: format!("{:?}", node.kind()),
            label: node.props().label.chars().take(80).collect(),
            role: node.props().text.role.clone(),
            height: format!("{:?}", node.props().common.height),
        })
    }

    pub(super) fn ui_nodes_by_role(
        scene: &crate::preview::PreviewScene,
        role: &str,
    ) -> Vec<UiNodeSample> {
        let mut nodes = Vec::new();
        Self::collect_ui_nodes_by_role(scene.tree.root(), role, &mut nodes);
        nodes
    }

    pub(super) fn row_loss_targets(
        scene: &crate::preview::PreviewScene,
        bands: &[super::super::frame_surface_similarity::RowLossBand],
    ) -> Vec<RowLossTargetSample> {
        bands
            .iter()
            .map(|band| RowLossTargetSample {
                start: band.start,
                end: band.end,
                loss: band.loss,
                target: SurfaceParitySupport::target_at(scene, band.start),
            })
            .collect()
    }

    pub(super) fn collect_ui_nodes_by_role(
        node: &katana_ui_core::render_model::UiNode,
        role: &str,
        nodes: &mut Vec<UiNodeSample>,
    ) {
        if node.props().text.role == role {
            nodes.push(UiNodeSample {
                id: node.id().as_str().to_string(),
                kind: format!("{:?}", node.kind()),
                label: node.props().label.chars().take(80).collect(),
                role: node.props().text.role.clone(),
                height: format!("{:?}", node.props().common.height),
            });
        }
        for child in node.children() {
            Self::collect_ui_nodes_by_role(child, role, nodes);
        }
    }

    pub(super) fn find_ui_node<'a>(
        node: &'a katana_ui_core::render_model::UiNode,
        node_id: &str,
    ) -> Option<&'a katana_ui_core::render_model::UiNode> {
        if node.id().as_str() == node_id {
            return Some(node);
        }
        node.children()
            .iter()
            .find_map(|child| Self::find_ui_node(child, node_id))
    }
}
