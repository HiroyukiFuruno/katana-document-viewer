use super::{
    CONTENT_SCALE_PERCENT, DIAGRAM_CONTROL_MARGIN_PX, DISPLAY_SIZE_MILLI,
    EXPORT_MEDIA_VERTICAL_MARGIN_PX, FULLSCREEN_CLOSE_CONTROL_MARGIN_PX,
    KATANA_MIN_CONTROL_CONTAINER_HEIGHT_PX, KucNodeFactory, UiDimension, UiEdgeInsets, UiNode,
    UiVisualRole, ViewerNode,
};

impl<'a> KucNodeFactory<'a> {
    pub(super) fn media_control_container_height(media: &UiNode) -> u16 {
        let content_height = match media.props().common.height {
            UiDimension::Px(height) => height,
            _ => Self::logical_media_height(media),
        };
        let height = if media.props().visual_role == UiVisualRole::ExportMediaFrame {
            content_height.saturating_add(EXPORT_MEDIA_VERTICAL_MARGIN_PX.saturating_mul(2))
        } else {
            content_height
        };
        if media.props().visual_role == UiVisualRole::ExportMediaFrame {
            return height;
        }
        height.max(KATANA_MIN_CONTROL_CONTAINER_HEIGHT_PX)
    }

    pub(super) fn diagram_control_container_height(
        &self,
        node: &ViewerNode,
        media: &UiNode,
    ) -> u16 {
        if self.diagram_fullscreen_open(node)
            && let Some(height) = self.fullscreen_viewport_height
        {
            return height.min(u32::from(u16::MAX)) as u16;
        }
        Self::media_control_container_height(media)
    }

    pub(super) fn fullscreen_control_container_width(&self) -> u32 {
        self.fullscreen_viewport_width
            .unwrap_or(self.max_media_width)
    }

    pub(in super::super) fn clamped_viewport_extent(value: u32) -> u16 {
        value.min(u32::from(u16::MAX)) as u16
    }

    pub(super) fn logical_media_height(media: &UiNode) -> u16 {
        let surface = &media.props().image_surface;
        if surface.display_height_milli > 0 {
            return (surface.display_height_milli as f32 / DISPLAY_SIZE_MILLI)
                .ceil()
                .min(f32::from(u16::MAX)) as u16;
        }
        if surface.display_height > 0 {
            return surface.display_height.min(u32::from(u16::MAX)) as u16;
        }
        let scale = u64::from(surface.content_scale.max(1));
        let logical = (u64::from(surface.height) * CONTENT_SCALE_PERCENT)
            .div_ceil(scale)
            .max(1);
        logical.min(u64::from(u16::MAX)) as u16
    }

    pub(super) fn diagram_top_overlay_margin(&self, node: &ViewerNode) -> UiEdgeInsets {
        let margin = if self.diagram_fullscreen_open(node) {
            FULLSCREEN_CLOSE_CONTROL_MARGIN_PX
        } else {
            DIAGRAM_CONTROL_MARGIN_PX
        };
        UiEdgeInsets {
            top: UiDimension::px(margin),
            right: UiDimension::px(margin),
            bottom: UiDimension::px(0),
            left: UiDimension::px(0),
        }
    }

    pub(super) fn diagram_bottom_overlay_margin() -> UiEdgeInsets {
        UiEdgeInsets {
            top: UiDimension::px(0),
            right: UiDimension::px(DIAGRAM_CONTROL_MARGIN_PX),
            bottom: UiDimension::px(DIAGRAM_CONTROL_MARGIN_PX),
            left: UiDimension::px(0),
        }
    }
}
