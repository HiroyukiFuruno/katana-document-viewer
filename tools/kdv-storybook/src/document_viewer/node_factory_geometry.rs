use super::{
    KATANA_MEDIA_ROW_IMAGE_TOP_INSET_PX, KucNodeFactory, Stack, UiDimension, UiEdgeInsets, UiNode,
    UiNodeKind, UiPosition, UiVisualRole, ViewerNode, ViewerNodeKind,
};

impl<'a> KucNodeFactory<'a> {
    pub(super) fn viewer_height_for_rendered_node(
        &self,
        ui_node: &UiNode,
        node: &ViewerNode,
    ) -> UiDimension {
        if matches!(node.kind, ViewerNodeKind::Diagram { .. })
            && self.diagram_fullscreen_open(node)
            && matches!(ui_node.props().visual_role, UiVisualRole::MediaFrame)
            && !matches!(ui_node.props().common.height, UiDimension::Auto)
        {
            return ui_node.props().common.height.clone();
        }
        if matches!(node.kind, ViewerNodeKind::Diagram { .. })
            && matches!(ui_node.props().visual_role, UiVisualRole::ExportMediaFrame)
            && !matches!(ui_node.props().common.height, UiDimension::Auto)
        {
            return ui_node.props().common.height.clone();
        }
        let viewer_height = Self::viewer_height(node);
        if self.export_surface
            && ui_node.kind() == UiNodeKind::Text
            && matches!(node.kind, ViewerNodeKind::Paragraph)
            && let UiDimension::Px(viewer_height_px) = viewer_height
        {
            let wrapped_height = self.body_line_height_px().saturating_mul(
                u16::try_from(ui_node.props().label.lines().count().max(1)).unwrap_or(u16::MAX),
            );
            return UiDimension::Px(viewer_height_px.max(wrapped_height));
        }
        if matches!(node.kind, ViewerNodeKind::Diagram { .. })
            && matches!(ui_node.props().visual_role, UiVisualRole::MediaFrame)
            && let (UiDimension::Px(viewer), UiDimension::Px(media)) =
                (&viewer_height, &ui_node.props().common.height)
        {
            return UiDimension::Px((*viewer).max(*media));
        }
        viewer_height
    }

    pub(super) fn media_row_wrapper(
        ui_node: UiNode,
        node: &ViewerNode,
        width: UiDimension,
        height: UiDimension,
    ) -> UiNode {
        let node_id = node.node_id.0.clone();
        let visual_role = ui_node.props().visual_role;
        let media = ui_node.position(UiPosition::Absolute).margin(UiEdgeInsets {
            top: UiDimension::Px(KATANA_MEDIA_ROW_IMAGE_TOP_INSET_PX),
            ..UiEdgeInsets::default()
        });
        let wrapper: UiNode = Stack::new().child(media).into();
        let common = wrapper
            .props()
            .common
            .clone()
            .semantic_node_id(node_id.clone());
        wrapper
            .common(common)
            .visual_role(visual_role)
            .width(width)
            .height(height)
            .stable_node_id(node_id.clone())
            .stable_state_id(node_id)
    }

    pub(super) fn interactive_text_with_viewer_height(
        ui_node: UiNode,
        node: &ViewerNode,
        width: UiDimension,
        height: UiDimension,
    ) -> UiNode {
        let node_id = node.node_id.0.clone();
        let text_common = ui_node
            .props()
            .common
            .clone()
            .semantic_node_id(node_id.clone());
        ui_node
            .common(text_common)
            .width(width)
            .height(height)
            .stable_node_id(node_id.clone())
            .stable_state_id(node_id)
    }

    pub(super) fn viewer_width_for_node(
        &self,
        node: &ViewerNode,
        rendered_kind: UiNodeKind,
    ) -> UiDimension {
        if matches!(node.kind, ViewerNodeKind::Diagram { .. }) && self.diagram_fullscreen_open(node)
        {
            return UiDimension::Px(Self::clamped_viewport_extent(
                self.fullscreen_viewport_width
                    .unwrap_or(self.max_media_width),
            ));
        }
        let width = match node.kind {
            ViewerNodeKind::Diagram { .. } | ViewerNodeKind::Image | ViewerNodeKind::Math => {
                self.max_media_width
            }
            ViewerNodeKind::Table if rendered_kind == UiNodeKind::Row => {
                node.rect.width.round().max(1.0) as u32
            }
            _ => self.content_width,
        };
        UiDimension::Px(Self::clamped_width(width))
    }

    pub(super) fn clamped_width(value: u32) -> u16 {
        value.min(u32::from(u16::MAX)) as u16
    }

    pub(super) fn rule_width(max_media_width: u32) -> u16 {
        u16::try_from(max_media_width.min(u32::from(u16::MAX))).unwrap_or(u16::MAX)
    }
}
