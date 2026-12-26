use super::{
    DIAGRAM_EXPORT_MAX_WIDTH, KucNodeFactory, MATH_MAX_WIDTH, UiNode, UiVisualRole, ViewerNode,
    ViewerNodeKind, capped_diagram_height, capped_diagram_width, display_height_for_width,
    fullscreen_diagram_width,
};

impl<'a> KucNodeFactory<'a> {
    pub(super) fn export_surface_media_node(&self, media: UiNode) -> UiNode {
        if self.export_surface {
            return media.visual_role(UiVisualRole::ExportMediaFrame);
        }
        media.visual_role(UiVisualRole::MediaFrame)
    }

    pub(super) fn media_viewport_state(
        &self,
        node: &ViewerNode,
    ) -> Option<&katana_document_viewer::DiagramViewportState> {
        match node.kind {
            ViewerNodeKind::Diagram { .. } => self
                .diagram_viewports
                .and_then(|viewports| viewports.get(node.node_id.0.as_str())),
            ViewerNodeKind::Image => self
                .image_viewports
                .and_then(|viewports| viewports.get(node.node_id.0.as_str())),
            _ => None,
        }
    }

    pub(super) fn display_width(
        &self,
        node: &ViewerNode,
        surface: &katana_document_viewer::ViewerImageSurface,
    ) -> f32 {
        if self.export_surface && matches!(node.kind, ViewerNodeKind::Diagram { .. }) {
            return capped_diagram_width(surface.display_width, DIAGRAM_EXPORT_MAX_WIDTH);
        }
        if self.diagram_fullscreen_open(node) {
            return fullscreen_diagram_width(
                surface,
                self.max_media_width,
                self.fullscreen_viewport_width,
                self.fullscreen_viewport_height,
            );
        }
        surface.display_width
    }

    pub(super) fn display_height(
        &self,
        node: &ViewerNode,
        surface: &katana_document_viewer::ViewerImageSurface,
    ) -> f32 {
        if self.export_surface && matches!(node.kind, ViewerNodeKind::Diagram { .. }) {
            return capped_diagram_height(
                surface.display_width,
                surface.display_height,
                DIAGRAM_EXPORT_MAX_WIDTH,
            );
        }
        if self.diagram_fullscreen_open(node) {
            return display_height_for_width(
                surface.display_width,
                surface.display_height,
                fullscreen_diagram_width(
                    surface,
                    self.max_media_width,
                    self.fullscreen_viewport_width,
                    self.fullscreen_viewport_height,
                ),
            );
        }
        surface.display_height
    }

    pub(in super::super) fn diagram_fullscreen_open(&self, node: &ViewerNode) -> bool {
        matches!(node.kind, ViewerNodeKind::Diagram { .. })
            && self
                .media_viewport_state(node)
                .is_some_and(|state| state.fullscreen_open)
    }

    pub(in super::super) fn media_max_width(&self, node: &ViewerNode) -> u32 {
        match node.kind {
            ViewerNodeKind::Diagram { .. } => self.diagram_raster_max_width(),
            ViewerNodeKind::Math => MATH_MAX_WIDTH,
            _ => self.max_media_width,
        }
    }

    pub(super) fn diagram_raster_max_width(&self) -> u32 {
        if self.export_surface {
            return DIAGRAM_EXPORT_MAX_WIDTH;
        }
        self.max_media_width
    }
}
