use super::KucNodeFactory;
use katana_document_viewer::{
    ViewerMediaControlAction, ViewerMediaControlKind, ViewerMediaControlSet,
    ViewerMediaControlSpec, ViewerNode, ViewerNodeKind,
};
use katana_ui_core::atom::Button;
use katana_ui_core::layout::Stack;
use katana_ui_core::render_model::{
    UiDimension, UiEdgeInsets, UiIconProps, UiNode, UiNodeKind, UiPosition, UiStateId,
    UiVisualRole, UiZIndex,
};

const DIAGRAM_CONTROL_MARGIN_PX: u16 = 8;
const FULLSCREEN_CLOSE_CONTROL_MARGIN_PX: u16 = 20;
const KATANA_MIN_CONTROL_CONTAINER_HEIGHT_PX: u16 = 145;
pub(super) const EXPORT_MEDIA_VERTICAL_MARGIN_PX: u16 = 18;
const DISPLAY_SIZE_MILLI: f32 = 1000.0;
const CONTENT_SCALE_PERCENT: u64 = 100;

impl<'a> KucNodeFactory<'a> {
    pub(super) fn media_with_controls(&self, node: &ViewerNode, media: UiNode) -> UiNode {
        if matches!(node.kind, ViewerNodeKind::Diagram { .. }) && !self.media_controls_enabled(node)
        {
            return Self::diagram_media_frame(media);
        }
        if !self.media_controls_enabled(node) {
            return media;
        }
        if matches!(node.kind, ViewerNodeKind::Image) {
            return self.image_media_with_controls(node, media);
        }
        if matches!(node.kind, ViewerNodeKind::Diagram { .. }) {
            return self.diagram_media_with_controls(node, media);
        }
        media
    }

    fn diagram_media_with_controls(&self, node: &ViewerNode, media: UiNode) -> UiNode {
        let container_height = self.diagram_control_container_height(node, &media);
        let media = media.height(UiDimension::px(container_height));
        let mut stack = Stack::new();
        if self.diagram_fullscreen_open(node) {
            stack = stack.child(self.diagram_fullscreen_backdrop(node, container_height));
        }
        stack = stack
            .child(media)
            .child(
                self.diagram_controls_grid(node)
                    .position(UiPosition::Absolute)
                    .margin(Self::diagram_bottom_overlay_margin())
                    .z_index(UiZIndex::value(2)),
            )
            .child(
                self.diagram_top_controls(node)
                    .position(UiPosition::Absolute)
                    .margin(self.diagram_top_overlay_margin(node))
                    .z_index(UiZIndex::value(2)),
            );
        let mut frame = UiNode::from(stack)
            .height(UiDimension::px(container_height))
            .visual_role(UiVisualRole::MediaFrame);
        if self.diagram_fullscreen_open(node) {
            frame = frame.width(UiDimension::px(Self::clamped_viewport_extent(
                self.fullscreen_control_container_width(),
            )));
        }
        frame
    }

    fn diagram_fullscreen_backdrop(&self, node: &ViewerNode, container_height: u16) -> UiNode {
        let spec = ViewerMediaControlSet::diagram_fullscreen_control();
        UiNode::new(UiNodeKind::Stack, "")
            .stable_node_id(format!("viewer-diagram-backdrop:{}", node.node_id.0))
            .width(UiDimension::px(Self::clamped_viewport_extent(
                self.fullscreen_control_container_width(),
            )))
            .height(UiDimension::px(container_height))
            .position(UiPosition::Absolute)
            .z_index(UiZIndex::value(0))
            .surface_control_action(
                Self::media_host_action_id(spec.kind, spec.command),
                spec.command,
                &node.node_id.0,
            )
    }

    fn diagram_media_frame(media: UiNode) -> UiNode {
        let visual_role = if media.props().visual_role == UiVisualRole::ExportMediaFrame {
            UiVisualRole::ExportMediaFrame
        } else {
            UiVisualRole::MediaFrame
        };
        let container_height = Self::media_control_container_height(&media);
        if visual_role == UiVisualRole::ExportMediaFrame {
            // KUC の描画器が上余白を付与し、子ノードの高さでクリップする。
            let media = media
                .height(UiDimension::px(container_height))
                .position(UiPosition::Absolute);
            return UiNode::from(Stack::new().child(media))
                .height(UiDimension::px(container_height))
                .visual_role(UiVisualRole::ExportMediaFrame);
        }
        media
            .height(UiDimension::px(container_height))
            .visual_role(visual_role)
    }

    pub(super) fn media_controls_enabled(&self, node: &ViewerNode) -> bool {
        match node.kind {
            ViewerNodeKind::Image => self.interaction.image_controls_enabled,
            ViewerNodeKind::Diagram { .. } => self.interaction.diagram_controls_enabled,
            _ => false,
        }
    }
}

#[path = "node_factory_media_controls/geometry.rs"]
mod geometry;

#[path = "node_factory_media_controls/host_actions.rs"]
mod host_actions;
