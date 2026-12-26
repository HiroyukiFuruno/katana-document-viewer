use super::{
    Artifact, ArtifactId, ImageSurface, KucNodeFactory, KucNodeLabels, UiImageSurfaceFit,
    UiImageSurfaceTransform, UiNode, ViewerArtifactSearchResolver, ViewerImageSurfaceError,
    ViewerImageSurfaceFactory, ViewerNode,
};

impl<'a> KucNodeFactory<'a> {
    pub(super) fn fullscreen_diagram_surface(
        &self,
        node: &ViewerNode,
        artifact: &Artifact,
    ) -> Result<katana_document_viewer::ViewerImageSurface, ViewerImageSurfaceError> {
        if let Some(background) = self.viewer_background {
            return ViewerImageSurfaceFactory::from_fullscreen_diagram_artifact_with_background(
                artifact,
                self.media_max_width(node),
                background,
            );
        }
        ViewerImageSurfaceFactory::from_fullscreen_diagram_artifact(
            artifact,
            self.media_max_width(node),
        )
    }

    pub(super) fn diagram_surface(
        &self,
        node: &ViewerNode,
        artifact: &Artifact,
    ) -> Result<katana_document_viewer::ViewerImageSurface, ViewerImageSurfaceError> {
        if let Some(background) = self.viewer_background {
            return ViewerImageSurfaceFactory::from_diagram_artifact_with_background(
                artifact,
                self.media_max_width(node),
                background,
            );
        }
        ViewerImageSurfaceFactory::from_diagram_artifact(artifact, self.media_max_width(node))
    }

    pub(in super::super) fn image_surface_node(
        &self,
        node: &ViewerNode,
        artifact_id: &ArtifactId,
        surface: katana_document_viewer::ViewerImageSurface,
    ) -> UiNode {
        self.image_surface_node_for_artifact(
            node,
            artifact_id,
            surface,
            self.artifacts.find(artifact_id),
        )
    }

    pub(super) fn image_surface_node_for_artifact(
        &self,
        node: &ViewerNode,
        artifact_id: &ArtifactId,
        surface: katana_document_viewer::ViewerImageSurface,
        artifact: Option<&Artifact>,
    ) -> UiNode {
        let label = KucNodeLabels::media_label(node);
        let display_width = self.display_width(node, &surface);
        let display_height = self.display_height(node, &surface);
        match ImageSurface::from_rgba(
            label.clone(),
            surface.fingerprint,
            surface.width,
            surface.height,
            surface.rgba,
        ) {
            Ok(image) => {
                let mut image = image
                    .content_scale(surface.content_scale)
                    .display_size_exact(display_width, display_height)
                    .fit(UiImageSurfaceFit::Contain)
                    .accessibility_label(label);
                if self.interaction.selection_enabled
                    && let Some(text) =
                        artifact.and_then(ViewerArtifactSearchResolver::artifact_text)
                {
                    image = image.selection_text(text);
                }
                let media_node: UiNode = self.image_surface_transform(node, image).into();
                self.export_surface_media_node(media_node)
            }
            Err(error) => {
                eprintln!(
                    "[kdv-kuc] invalid image surface for {}: {error}",
                    artifact_id.0
                );
                self.media_error_node()
            }
        }
    }

    pub(super) fn image_surface_transform(
        &self,
        node: &ViewerNode,
        image: ImageSurface,
    ) -> ImageSurface {
        let Some(state) = self.media_viewport_state(node) else {
            return image;
        };
        image.transform(UiImageSurfaceTransform::new(
            (state.zoom * 100.0).round().max(1.0) as u32,
            state.pan.x.round() as i32,
            state.pan.y.round() as i32,
        ))
    }
}
