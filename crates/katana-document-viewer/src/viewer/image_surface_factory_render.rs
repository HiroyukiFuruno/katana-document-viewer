use super::super::image_surface_cache::ViewerImageSurfaceCache;
use super::{ViewerImageSurface, ViewerImageSurfaceError, ViewerImageSurfaceFactory};
use super::{diagram_display_max_width, diagram_display_scale, fit_diagram_display_size};
use crate::artifact::{Artifact, ArtifactFormat};

impl ViewerImageSurfaceFactory {
    pub(super) fn from_diagram_artifact_with_optional_background(
        artifact: &Artifact,
        max_width: u32,
        background: Option<[u8; 4]>,
    ) -> Result<ViewerImageSurface, ViewerImageSurfaceError> {
        match artifact.manifest.format {
            ArtifactFormat::Svg => {
                let max_width = diagram_display_max_width(max_width);
                let svg = std::str::from_utf8(&artifact.bytes.bytes)
                    .map_err(|_| ViewerImageSurfaceError::InvalidSvgEncoding)?;
                let content_scale = Self::diagram_preview_content_scale(svg, max_width, None)
                    .unwrap_or(Self::SVG_CONTENT_SCALE);
                Self::from_svg_artifact_with_root_font_size_and_content_scale(
                    artifact,
                    max_width,
                    None,
                    content_scale,
                    background,
                )
                .map(|surface| fit_diagram_display_size(surface, max_width))
            }
            _ => Self::from_artifact(artifact, max_width),
        }
    }

    pub(super) fn from_fullscreen_diagram_artifact_with_optional_background(
        artifact: &Artifact,
        max_width: u32,
        background: Option<[u8; 4]>,
    ) -> Result<ViewerImageSurface, ViewerImageSurfaceError> {
        match artifact.manifest.format {
            ArtifactFormat::Svg => {
                let max_width = diagram_display_max_width(max_width);
                let svg = std::str::from_utf8(&artifact.bytes.bytes)
                    .map_err(|_| ViewerImageSurfaceError::InvalidSvgEncoding)?;
                let content_scale = Self::diagram_fullscreen_content_scale(svg, max_width, None)
                    .unwrap_or(Self::SVG_CONTENT_SCALE);
                Self::from_svg_artifact_with_root_font_size_and_content_scale(
                    artifact,
                    max_width,
                    None,
                    content_scale,
                    background,
                )
            }
            _ => Self::from_artifact(artifact, max_width),
        }
    }

    pub(super) fn diagram_preview_content_scale(
        svg: &str,
        max_width: u32,
        root_font_size: Option<f32>,
    ) -> Option<u32> {
        let (display_width, _) =
            crate::export_surface_svg::SurfaceSvgRasterizer::display_size(svg, root_font_size)?;
        let preview_width = display_width * diagram_display_scale(display_width, max_width);
        let rounded_preview_width = preview_width.round().max(1.0);
        let target_physical_width = rounded_preview_width * Self::STORYBOOK_RETINA_CANVAS_SCALE;
        let aligned_scale = (target_physical_width * 100.0 / display_width).floor() as u32;
        Some(aligned_scale.max(Self::SVG_CONTENT_SCALE))
    }

    pub(super) fn diagram_fullscreen_content_scale(
        svg: &str,
        max_width: u32,
        root_font_size: Option<f32>,
    ) -> Option<u32> {
        let (display_width, _) =
            crate::export_surface_svg::SurfaceSvgRasterizer::display_size(svg, root_font_size)?;
        let target_width = diagram_display_max_width(max_width) as f32;
        let target_physical_width = target_width * Self::STORYBOOK_RETINA_CANVAS_SCALE;
        let aligned_scale = (target_physical_width * 100.0 / display_width).ceil() as u32;
        Some(aligned_scale.max(Self::SVG_CONTENT_SCALE))
    }

    pub fn from_svg_str(
        fingerprint: impl Into<String>,
        svg: &str,
        max_width: u32,
    ) -> Result<ViewerImageSurface, ViewerImageSurfaceError> {
        Self::from_svg_str_with_root_font_size(fingerprint, svg, max_width, None)
    }

    pub fn from_svg_str_with_root_font_size(
        fingerprint: impl Into<String>,
        svg: &str,
        max_width: u32,
        root_font_size: Option<f32>,
    ) -> Result<ViewerImageSurface, ViewerImageSurfaceError> {
        Self::from_svg_str_with_root_font_size_and_content_scale(
            fingerprint,
            svg,
            max_width,
            root_font_size,
            Self::SVG_CONTENT_SCALE,
            None,
        )
    }

    pub(super) fn from_svg_str_with_root_font_size_and_content_scale(
        fingerprint: impl Into<String>,
        svg: &str,
        max_width: u32,
        root_font_size: Option<f32>,
        content_scale: u32,
        background: Option<[u8; 4]>,
    ) -> Result<ViewerImageSurface, ViewerImageSurfaceError> {
        let fingerprint = Self::svg_surface_fingerprint(
            fingerprint.into(),
            svg,
            max_width,
            root_font_size,
            content_scale,
            background,
        );
        if let Some(surface) = ViewerImageSurfaceCache::get(&fingerprint) {
            return Ok(surface);
        }
        let image = Self::rasterize_svg(svg, max_width, root_font_size, content_scale)?;
        Ok(Self::cache_surface(
            fingerprint,
            image,
            content_scale,
            background,
        ))
    }

    pub(super) fn from_svg_artifact(
        artifact: &Artifact,
        max_width: u32,
    ) -> Result<ViewerImageSurface, ViewerImageSurfaceError> {
        Self::from_svg_artifact_with_root_font_size(artifact, max_width, None)
    }

    pub(super) fn from_svg_artifact_with_root_font_size(
        artifact: &Artifact,
        max_width: u32,
        root_font_size: Option<f32>,
    ) -> Result<ViewerImageSurface, ViewerImageSurfaceError> {
        Self::from_svg_artifact_with_root_font_size_and_content_scale(
            artifact,
            max_width,
            root_font_size,
            Self::SVG_CONTENT_SCALE,
            None,
        )
    }

    fn from_svg_artifact_with_root_font_size_and_content_scale(
        artifact: &Artifact,
        max_width: u32,
        root_font_size: Option<f32>,
        content_scale: u32,
        background: Option<[u8; 4]>,
    ) -> Result<ViewerImageSurface, ViewerImageSurfaceError> {
        let svg = std::str::from_utf8(&artifact.bytes.bytes)
            .map_err(|_| ViewerImageSurfaceError::InvalidSvgEncoding)?;
        Self::from_svg_str_with_root_font_size_and_content_scale(
            artifact.manifest.id.0.clone(),
            svg,
            max_width,
            root_font_size,
            content_scale,
            background,
        )
    }
}
