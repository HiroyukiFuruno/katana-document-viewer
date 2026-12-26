use super::{ViewerImageSurface, ViewerImageSurfaceError, ViewerImageSurfaceFactory};
use crate::artifact::{Artifact, ArtifactFormat};

impl ViewerImageSurfaceFactory {
    const RASTER_CONTENT_SCALE: u32 = 100;
    const SURFACE_RENDERER_TOKEN: &'static str =
        "image-surface-resvg-usvg-system-embedded-epaint-fonts-v3";
    const SVG_CONTENT_SCALE: u32 = 200;
    const STORYBOOK_RETINA_CANVAS_SCALE: f32 = 2.0;

    pub fn from_math_artifact(
        artifact: &Artifact,
    ) -> Result<ViewerImageSurface, ViewerImageSurfaceError> {
        match artifact.manifest.format {
            ArtifactFormat::Svg => Self::from_svg_artifact_with_root_font_size(
                artifact,
                crate::export_surface::MATH_MAX_WIDTH,
                Some(crate::export_surface::BODY_FONT_SIZE),
            ),
            format => Err(ViewerImageSurfaceError::UnsupportedFormat(format)),
        }
    }

    pub fn from_artifact(
        artifact: &Artifact,
        max_width: u32,
    ) -> Result<ViewerImageSurface, ViewerImageSurfaceError> {
        match artifact.manifest.format {
            ArtifactFormat::Svg => Self::from_svg_artifact(artifact, max_width),
            ArtifactFormat::Png
            | ArtifactFormat::Jpeg
            | ArtifactFormat::Gif
            | ArtifactFormat::Webp
            | ArtifactFormat::Bmp => Self::from_raster_artifact(artifact),
            format => Err(ViewerImageSurfaceError::UnsupportedFormat(format)),
        }
    }

    pub fn from_diagram_artifact(
        artifact: &Artifact,
        max_width: u32,
    ) -> Result<ViewerImageSurface, ViewerImageSurfaceError> {
        Self::from_diagram_artifact_with_optional_background(artifact, max_width, None)
    }

    pub fn from_export_surface_diagram_artifact(
        artifact: &Artifact,
        max_width: u32,
    ) -> Result<ViewerImageSurface, ViewerImageSurfaceError> {
        match artifact.manifest.format {
            ArtifactFormat::Svg => Self::from_export_surface_svg_artifact(artifact, max_width),
            _ => Self::from_artifact(artifact, max_width),
        }
    }

    pub fn from_diagram_artifact_with_background(
        artifact: &Artifact,
        max_width: u32,
        background: [u8; 4],
    ) -> Result<ViewerImageSurface, ViewerImageSurfaceError> {
        Self::from_diagram_artifact_with_optional_background(artifact, max_width, Some(background))
    }

    pub fn from_fullscreen_diagram_artifact(
        artifact: &Artifact,
        max_width: u32,
    ) -> Result<ViewerImageSurface, ViewerImageSurfaceError> {
        Self::from_fullscreen_diagram_artifact_with_optional_background(artifact, max_width, None)
    }

    pub fn from_fullscreen_diagram_artifact_with_background(
        artifact: &Artifact,
        max_width: u32,
        background: [u8; 4],
    ) -> Result<ViewerImageSurface, ViewerImageSurfaceError> {
        Self::from_fullscreen_diagram_artifact_with_optional_background(
            artifact,
            max_width,
            Some(background),
        )
    }
}

#[path = "image_surface_factory_fingerprint.rs"]
mod fingerprint;
#[path = "image_surface_factory_render.rs"]
mod render;

fn background_fingerprint(background: [u8; 4]) -> String {
    format!(
        "{:02x}{:02x}{:02x}{:02x}",
        background[0], background[1], background[2], background[3]
    )
}

fn fit_diagram_display_size(mut surface: ViewerImageSurface, max_width: u32) -> ViewerImageSurface {
    if !surface.display_width.is_finite()
        || !surface.display_height.is_finite()
        || surface.display_width <= 0.0
        || surface.display_height <= 0.0
    {
        return surface;
    }
    let scale = diagram_display_scale(surface.display_width, max_width);
    surface.display_width = (surface.display_width * scale).max(1.0);
    surface.display_height = (surface.display_height * scale).max(1.0);
    surface
}

fn diagram_display_scale(display_width: f32, max_width: u32) -> f32 {
    let max_width = diagram_display_max_width(max_width) as f32;
    let fit_scale = (max_width / display_width).min(1.0);
    fit_scale.min(crate::viewer::VIEWER_DIAGRAM_DISPLAY_SCALE)
}

fn diagram_display_max_width(max_width: u32) -> u32 {
    max_width.clamp(1, crate::viewer::VIEWER_DIAGRAM_DISPLAY_MAX_WIDTH)
}

#[cfg(test)]
#[path = "image_surface_factory_private_tests.rs"]
mod tests;
