use super::*;

impl MatrixSupport {
    pub(super) fn count_role(node: &UiNode, role: &str) -> usize {
        usize::from(node.props().text.role == role)
            + node
                .children()
                .iter()
                .map(|child| Self::count_role(child, role))
                .sum::<usize>()
    }

    pub(super) fn count_style(node: &UiNode, style: &str) -> usize {
        usize::from(
            node.props()
                .style_classes
                .iter()
                .any(|value| value == style),
        ) + node
            .children()
            .iter()
            .map(|child| Self::count_style(child, style))
            .sum::<usize>()
    }

    pub(super) fn count_kind(node: &UiNode, expected: UiNodeKind) -> usize {
        usize::from(node.kind() == expected)
            + node
                .children()
                .iter()
                .map(|child| Self::count_kind(child, expected))
                .sum::<usize>()
    }

    pub(super) fn count_action(node: &UiNode, action: &str) -> usize {
        usize::from(node.props().interaction.value == action)
            + node
                .children()
                .iter()
                .map(|child| Self::count_action(child, action))
                .sum::<usize>()
    }

    pub(super) fn count_internal_diagram_action(scene: &PreviewScene, action: &str) -> usize {
        UiTreeSurfaceHost::new(scene.theme.clone())
            .document_node_hits(
                scene.tree.root(),
                UiTreeRenderArea {
                    x: 0,
                    y: 0,
                    width: Self::surface_width(scene),
                    height: scene.content_height.ceil().max(1.0) as usize,
                    scroll_y: 0.0,
                },
            )
            .iter()
            .filter_map(|hit| {
                KucDiagramControlResolver::internal_action_for_node(scene.tree.root(), &hit.node_id)
            })
            .filter(|resolved| resolved.command == action)
            .count()
    }

    pub(super) fn surface_width(scene: &PreviewScene) -> usize {
        scene
            .surface
            .as_ref()
            .map_or(800, |surface| surface.width.max(1) as usize)
    }

    pub(super) fn fixture_path(path: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../assets/fixtures/{path}"))
    }
}
