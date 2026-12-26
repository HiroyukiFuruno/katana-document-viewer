use super::media_geometry::{
    DIAGRAM_EXPORT_MAX_WIDTH, MATH_MAX_WIDTH, capped_diagram_height, capped_diagram_width,
    display_height_for_width, fullscreen_diagram_width,
};
use super::{KucNodeFactory, KucNodeLabels, media_controls::EXPORT_MEDIA_VERTICAL_MARGIN_PX};
use katana_document_viewer::{
    Artifact, ArtifactId, DiagnosticSeverity, ViewerArtifactSearchResolver,
    ViewerImageSurfaceError, ViewerImageSurfaceFactory, ViewerNode, ViewerNodeKind,
};
use katana_ui_core::atom::{ImageSurface, Spinner};
use katana_ui_core::layout::{AlignCenter, Row};
use katana_ui_core::render_model::{
    UiDimension, UiImageSurfaceFit, UiImageSurfaceTransform, UiNode, UiVisualRole,
};

impl<'a> KucNodeFactory<'a> {
    pub(super) fn media_node(&self, node: &ViewerNode) -> UiNode {
        let Some((artifact_id, artifact)) = self.media_artifact(node) else {
            return self.pending_node(node);
        };
        if Self::has_error_diagnostic(artifact) {
            eprintln!("[kdv-kuc] artifact render error for {}", artifact_id.0);
            return self.media_with_controls(node, self.media_error_node());
        }
        self.media_with_controls(
            node,
            self.render_media_artifact(node, artifact_id, artifact),
        )
    }

    fn media_artifact<'b>(
        &'b self,
        node: &'b ViewerNode,
    ) -> Option<(&'b ArtifactId, &'b Artifact)> {
        let artifact_id = node.artifact_id.as_ref()?;
        let artifact = self.artifacts.find(artifact_id)?;
        Some((artifact_id, artifact))
    }

    fn render_media_artifact(
        &self,
        node: &ViewerNode,
        artifact_id: &ArtifactId,
        artifact: &Artifact,
    ) -> UiNode {
        let surface = self.media_surface_for_artifact(node, artifact);
        match surface {
            Ok(surface) => {
                self.image_surface_node_for_artifact(node, artifact_id, surface, Some(artifact))
            }
            Err(error) => {
                eprintln!(
                    "[kdv-kuc] artifact rasterize error for {}: {error}",
                    artifact_id.0
                );
                self.media_error_node()
            }
        }
    }

    fn media_surface_for_artifact(
        &self,
        node: &ViewerNode,
        artifact: &Artifact,
    ) -> Result<katana_document_viewer::ViewerImageSurface, ViewerImageSurfaceError> {
        if matches!(node.kind, ViewerNodeKind::Math) {
            return ViewerImageSurfaceFactory::from_math_artifact(artifact);
        }
        if self.export_surface && matches!(node.kind, ViewerNodeKind::Diagram { .. }) {
            return ViewerImageSurfaceFactory::from_export_surface_diagram_artifact(
                artifact,
                self.media_max_width(node),
            );
        }
        if self.diagram_fullscreen_open(node) {
            return self.fullscreen_diagram_surface(node, artifact);
        }
        if matches!(node.kind, ViewerNodeKind::Diagram { .. }) {
            return self.diagram_surface(node, artifact);
        }
        ViewerImageSurfaceFactory::from_artifact(artifact, self.media_max_width(node))
    }

    fn pending_node(&self, node: &ViewerNode) -> UiNode {
        let pending: UiNode =
            AlignCenter::new()
                .child(Row::new().child(Spinner::new("loading")).child(
                    self.text_with_role(KucNodeLabels::rendering_label(node), "media-pending"),
                ))
                .into();
        if self.export_surface
            && matches!(node.kind, ViewerNodeKind::Diagram { .. })
            && !self.media_controls_enabled(node)
        {
            return pending
                .height(UiDimension::px(Self::pending_export_diagram_height(node)))
                .visual_role(UiVisualRole::ExportMediaFrame);
        }
        self.media_with_controls(node, pending)
    }

    fn pending_export_diagram_height(node: &ViewerNode) -> u16 {
        let content_height = node.rect.height.ceil().clamp(1.0, f32::from(u16::MAX)) as u16;
        content_height.saturating_add(EXPORT_MEDIA_VERTICAL_MARGIN_PX.saturating_mul(2))
    }

    fn media_error_node(&self) -> UiNode {
        self.text_with_role("media-error".to_string(), "media-error")
    }

    fn has_error_diagnostic(artifact: &Artifact) -> bool {
        artifact
            .manifest
            .diagnostics
            .entries
            .iter()
            .any(|entry| entry.severity == DiagnosticSeverity::Error)
    }
}

#[path = "node_factory_media_impl/surfaces.rs"]
mod surfaces;

#[path = "node_factory_media_impl/dimensions.rs"]
mod dimensions;
