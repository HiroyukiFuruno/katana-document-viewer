use super::super::planned_node::PlannedNode;
use super::super::types::ViewerDiagramKind;
use super::{
    DIAGRAM_MAX_WIDTH, MEDIA_VERTICAL_MARGIN, SURFACE_CONTENT_WIDTH, ViewerHeightMode,
    ViewerMediaHeight,
};
use crate::viewer::VIEWER_DIAGRAM_DISPLAY_MAX_WIDTH;
use crate::{Artifact, ArtifactId, ViewerImageSurfaceFactory};

const DIAGRAM_MIN_CONTAINER_HEIGHT: f32 = 145.0;
impl ViewerMediaHeight {
    pub(super) fn diagram_height(
        artifacts: &[Artifact],
        planned: &PlannedNode,
        _kind: ViewerDiagramKind,
        content_width: u32,
        height_mode: ViewerHeightMode,
    ) -> Option<f32> {
        Self::diagram_content_height(
            artifacts,
            planned,
            Self::diagram_max_width(content_width, height_mode),
            height_mode,
        )
        .map(|height| Self::diagram_container_height(height, height_mode))
    }

    fn diagram_container_height(height: f32, height_mode: ViewerHeightMode) -> f32 {
        match height_mode {
            // KatanA の interactive diagram は 145px 最小値以外に行高を足さない。
            // 共通 media margin は export と非 diagram の契約として維持する。
            ViewerHeightMode::InteractivePreview => height.max(DIAGRAM_MIN_CONTAINER_HEIGHT),
            ViewerHeightMode::ExportSurface => height + MEDIA_VERTICAL_MARGIN,
        }
    }

    fn diagram_max_width(content_width: u32, height_mode: ViewerHeightMode) -> u32 {
        match height_mode {
            ViewerHeightMode::InteractivePreview => {
                content_width.min(VIEWER_DIAGRAM_DISPLAY_MAX_WIDTH)
            }
            ViewerHeightMode::ExportSurface => DIAGRAM_MAX_WIDTH,
        }
        .max(1)
    }

    pub(super) fn svg_height(
        artifacts: &[Artifact],
        planned: &PlannedNode,
        max_width: u32,
    ) -> Option<f32> {
        Self::svg_content_height(artifacts, planned, max_width)
            .map(|height| height + MEDIA_VERTICAL_MARGIN)
    }

    pub(super) fn image_height(artifacts: &[Artifact], planned: &PlannedNode) -> Option<f32> {
        let artifact = Self::artifact(artifacts, planned.reference.as_ref()?.artifact_id.clone())?;
        let surface =
            ViewerImageSurfaceFactory::from_artifact(artifact, SURFACE_CONTENT_WIDTH).ok()?;
        Some(
            Self::scaled_height_to_max_width(
                surface.logical_width(),
                surface.logical_height(),
                SURFACE_CONTENT_WIDTH,
            ) + MEDIA_VERTICAL_MARGIN,
        )
    }

    pub(super) fn scaled_height_to_max_width(width: u32, height: u32, max_width: u32) -> f32 {
        if width <= max_width {
            return height as f32;
        }
        (height as f32 * max_width as f32 / width as f32)
            .round()
            .max(1.0)
    }

    fn svg_content_height(
        artifacts: &[Artifact],
        planned: &PlannedNode,
        max_width: u32,
    ) -> Option<f32> {
        let artifact = Self::artifact(artifacts, planned.reference.as_ref()?.artifact_id.clone())?;
        let surface = ViewerImageSurfaceFactory::from_artifact(artifact, max_width).ok()?;
        Some(Self::scaled_height_to_max_width(
            surface.logical_width(),
            surface.logical_height(),
            max_width,
        ))
    }

    fn diagram_content_height(
        artifacts: &[Artifact],
        planned: &PlannedNode,
        max_width: u32,
        height_mode: ViewerHeightMode,
    ) -> Option<f32> {
        let artifact = Self::artifact(artifacts, planned.reference.as_ref()?.artifact_id.clone())?;
        let surface = match height_mode {
            ViewerHeightMode::InteractivePreview => {
                ViewerImageSurfaceFactory::from_diagram_artifact(artifact, max_width).ok()?
            }
            ViewerHeightMode::ExportSurface => {
                ViewerImageSurfaceFactory::from_export_surface_diagram_artifact(artifact, max_width)
                    .ok()?
            }
        };
        Some(surface.display_height)
    }

    fn artifact(artifacts: &[Artifact], artifact_id: ArtifactId) -> Option<&Artifact> {
        artifacts
            .iter()
            .find(|artifact| artifact.manifest.id == artifact_id)
    }
}

#[cfg(test)]
#[path = "builder_media_export_height_tests.rs"]
mod export_tests;
#[cfg(test)]
#[path = "builder_media_interactive_height_tests.rs"]
mod interactive_tests;
