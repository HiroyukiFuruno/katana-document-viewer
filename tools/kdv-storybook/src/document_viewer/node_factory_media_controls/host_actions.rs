use super::{
    Button, KucNodeFactory, UiDimension, UiIconProps, UiNode, UiStateId, ViewerMediaControlAction,
    ViewerMediaControlKind, ViewerMediaControlSpec, ViewerNode,
};

impl<'a> KucNodeFactory<'a> {
    pub(in super::super) fn media_host_action_id(
        kind: ViewerMediaControlKind,
        action: &str,
    ) -> String {
        ViewerMediaControlAction::host_action_id_for(kind, action)
    }

    pub(in super::super) fn media_control_state_id(
        prefix: &str,
        node: &ViewerNode,
        spec: ViewerMediaControlSpec,
    ) -> UiStateId {
        UiStateId::new(format!("{prefix}:{}:{}", node.node_id.0, spec.command))
    }

    pub(in super::super) fn media_control_button(
        &self,
        node: &ViewerNode,
        spec: ViewerMediaControlSpec,
        state_prefix: &str,
    ) -> UiNode {
        self.media_control_button_base(node, spec, state_prefix)
            .surface_control_action(
                Self::media_host_action_id(spec.kind, spec.command),
                spec.command,
                &node.node_id.0,
            )
    }

    pub(in super::super) fn internal_media_control_button(
        &self,
        node: &ViewerNode,
        spec: ViewerMediaControlSpec,
        state_prefix: &str,
    ) -> UiNode {
        self.media_control_button_base(node, spec, state_prefix)
            .surface_control_target_id(node.node_id.0.clone())
    }

    pub(super) fn media_control_button_base(
        &self,
        node: &ViewerNode,
        spec: ViewerMediaControlSpec,
        state_prefix: &str,
    ) -> UiNode {
        let state_id = Self::media_control_state_id(state_prefix, node, spec);
        UiNode::from(
            Button::new(spec.label)
                .accessibility_label(spec.accessibility_label)
                .value(spec.command),
        )
        .icon(self.surface_control_icon(spec))
        .stable_node_id(state_id.as_str().to_string())
        .state_id(state_id)
        .width(UiDimension::px(spec.width_px))
        .height(UiDimension::px(spec.height_px))
    }

    pub(super) fn surface_control_icon(&self, spec: ViewerMediaControlSpec) -> UiIconProps {
        self.media_control_icons
            .icon_for(spec.command, spec.icon_svg)
    }
}
