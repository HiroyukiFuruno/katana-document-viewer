use super::*;

impl SurfaceParitySupport {
    pub(super) fn direct_child_y_for_role_and_label(
        root: &UiNode,
        role: &str,
        label_fragment: &str,
    ) -> Option<i32> {
        let column = root.children().first()?;
        let mut y = Self::padding_top_px(column);
        for child in column.children() {
            if child.props().text.role == role && child.props().label.contains(label_fragment) {
                return Some(y);
            }
            y += Self::node_height_px(child);
        }
        None
    }

    pub(super) fn direct_child_y_for_label(root: &UiNode, label_fragment: &str) -> Option<i32> {
        Self::direct_child_with_y_for_label(root, label_fragment).map(|(_, y)| y)
    }

    pub(super) fn direct_child_with_y_for_semantic_id<'a>(
        root: &'a UiNode,
        semantic_node_id: &str,
    ) -> Option<(&'a UiNode, i32)> {
        let column = root.children().first()?;
        let mut y = Self::padding_top_px(column);
        for child in column.children() {
            if child.props().common.semantic_node_id == semantic_node_id {
                return Some((child, y));
            }
            y += Self::node_height_px(child);
        }
        None
    }

    pub(super) fn direct_child_for_label<'a>(
        root: &'a UiNode,
        label_fragment: &str,
    ) -> Option<&'a UiNode> {
        Self::direct_child_with_y_for_label(root, label_fragment).map(|(node, _)| node)
    }

    pub(super) fn tree_y_for_label(root: &UiNode, label_fragment: &str) -> Option<i32> {
        Self::tree_node_with_y_for_label(root, label_fragment, 0).map(|(_, y)| y)
    }

    pub(super) fn tree_node_with_y_for_label<'a>(
        node: &'a UiNode,
        label_fragment: &str,
        y: i32,
    ) -> Option<(&'a UiNode, i32)> {
        if node.props().label.contains(label_fragment) {
            return Some((node, y));
        }
        let mut child_y = y + Self::padding_top_px(node);
        for child in node.children() {
            if let Some(result) = Self::tree_node_with_y_for_label(child, label_fragment, child_y) {
                return Some(result);
            }
            child_y += Self::node_height_px(child);
        }
        None
    }

    pub(super) fn direct_child_with_y_for_label<'a>(
        root: &'a UiNode,
        label_fragment: &str,
    ) -> Option<(&'a UiNode, i32)> {
        let column = root.children().first()?;
        let mut y = Self::padding_top_px(column);
        for child in column.children() {
            if child.props().label.contains(label_fragment) {
                return Some((child, y));
            }
            y += Self::node_height_px(child);
        }
        None
    }

    pub(super) fn target_y_for_raw(
        scene: &crate::preview::PreviewScene,
        raw_fragment: &str,
    ) -> Option<i32> {
        Self::target_for_raw(scene, raw_fragment).map(|target| target.rect.y.round() as i32)
    }

    pub(super) fn target_for_raw<'a>(
        scene: &'a crate::preview::PreviewScene,
        raw_fragment: &str,
    ) -> Option<&'a ViewerTarget> {
        scene
            .targets
            .iter()
            .find(|target| target.source.raw.text.contains(raw_fragment))
    }

    pub(super) fn padding_top_px(node: &UiNode) -> i32 {
        Self::dimension_px(&node.props().common.padding.top)
    }

    pub(super) fn node_height_px(node: &UiNode) -> i32 {
        if node.kind() == UiNodeKind::Text {
            return Self::dimension_px(&node.props().common.height);
        }
        Self::dimension_px(&node.props().common.height)
    }

    pub(super) fn dimension_px(value: &UiDimension) -> i32 {
        match value {
            UiDimension::Px(value) => i32::from(*value),
            _ => 0,
        }
    }
}
