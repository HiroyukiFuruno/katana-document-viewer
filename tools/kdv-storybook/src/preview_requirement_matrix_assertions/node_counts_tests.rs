use super::*;

impl<'a> PreviewRequirementAssertions<'a> {
    pub(super) fn count_role(&self, node: &UiNode, role: &str) -> usize {
        usize::from(node.props().text.role == role)
            + node
                .children()
                .iter()
                .map(|child| self.count_role(child, role))
                .sum::<usize>()
    }

    pub(super) fn count_style(&self, node: &UiNode, style: &str) -> usize {
        usize::from(
            node.props()
                .style_classes
                .iter()
                .any(|value| value == style),
        ) + node
            .children()
            .iter()
            .map(|child| self.count_style(child, style))
            .sum::<usize>()
    }

    pub(super) fn has_list_margin(&self, node: &UiNode, expected: u16) -> bool {
        matches!(
            node.props().common.margin.left,
            UiDimension::Px(value) if value == expected
        ) || node
            .children()
            .iter()
            .any(|child| self.has_list_margin(child, expected))
    }

    pub(super) fn count_kind(&self, node: &UiNode, expected: UiNodeKind) -> usize {
        usize::from(node.kind() == expected)
            + node
                .children()
                .iter()
                .map(|child| self.count_kind(child, expected))
                .sum::<usize>()
    }

    pub(super) fn count_action(&self, node: &UiNode, action: &str) -> usize {
        usize::from(node.props().interaction.value == action)
            + node
                .children()
                .iter()
                .map(|child| self.count_action(child, action))
                .sum::<usize>()
    }

    pub(super) fn count_internal_diagram_action(&self, action: &str) -> usize {
        UiTreeSurfaceHost::new(self.scene.theme.clone())
            .document_node_hits(
                self.scene.tree.root(),
                UiTreeRenderArea {
                    x: 0,
                    y: 0,
                    width: self.surface_width(),
                    height: self.scene.content_height.ceil().max(1.0) as usize,
                    scroll_y: 0.0,
                },
            )
            .iter()
            .filter_map(|hit| {
                KucDiagramControlResolver::internal_action_for_node(
                    self.scene.tree.root(),
                    &hit.node_id,
                )
            })
            .filter(|resolved| resolved.command == action)
            .count()
    }
}
