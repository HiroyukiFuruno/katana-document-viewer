use super::super::image_surface_cache::ViewerImageSurfaceCache;
use super::{ViewerImageSurface, ViewerImageSurfaceError, ViewerImageSurfaceFactory};
use crate::artifact::Artifact;

impl ViewerImageSurfaceFactory {
    pub(super) fn from_export_surface_svg_artifact(
        artifact: &Artifact,
        max_width: u32,
    ) -> Result<ViewerImageSurface, ViewerImageSurfaceError> {
        let svg = std::str::from_utf8(&artifact.bytes.bytes)
            .map_err(|_| ViewerImageSurfaceError::InvalidSvgEncoding)?;
        let fingerprint = Self::surface_fingerprint(
            artifact.manifest.id.0.clone(),
            svg.as_bytes(),
            max_width,
            None,
            Self::RASTER_CONTENT_SCALE,
            None,
        );
        if let Some(surface) = ViewerImageSurfaceCache::get(&fingerprint) {
            return Ok(surface);
        }
        let image = crate::export_surface_svg::SurfaceSvgRasterizer::rasterize(svg, max_width)
            .ok_or(ViewerImageSurfaceError::InvalidSvg)?
            .image;
        Ok(ViewerImageSurfaceCache::put(ViewerImageSurface {
            fingerprint,
            width: image.width(),
            height: image.height(),
            display_width: image.width() as f32,
            display_height: image.height() as f32,
            content_scale: Self::RASTER_CONTENT_SCALE,
            rgba: image.into_raw(),
        }))
    }

    pub(super) fn from_raster_artifact(
        artifact: &Artifact,
    ) -> Result<ViewerImageSurface, ViewerImageSurfaceError> {
        let image = image::load_from_memory(&artifact.bytes.bytes)
            .map_err(|error| ViewerImageSurfaceError::InvalidRaster(error.to_string()))?
            .to_rgba8();
        let fingerprint = Self::surface_fingerprint(
            artifact.manifest.id.0.clone(),
            &artifact.bytes.bytes,
            image.width(),
            None,
            Self::RASTER_CONTENT_SCALE,
            None,
        );
        if let Some(surface) = ViewerImageSurfaceCache::get(&fingerprint) {
            return Ok(surface);
        }
        Ok(ViewerImageSurfaceCache::put(ViewerImageSurface {
            fingerprint,
            width: image.width(),
            height: image.height(),
            display_width: image.width() as f32,
            display_height: image.height() as f32,
            content_scale: Self::RASTER_CONTENT_SCALE,
            rgba: image.into_raw(),
        }))
    }

    pub(crate) fn surface_fingerprint(
        base: String,
        bytes: &[u8],
        max_width: u32,
        root_font_size: Option<f32>,
        content_scale: u32,
        background: Option<[u8; 4]>,
    ) -> String {
        format!(
            "{}:bytes={}:max_width={}:root_font={}:scale={}:background={}:renderer={}",
            base,
            crate::cache_fingerprint::CacheFingerprint::for_bytes(bytes),
            max_width,
            root_font_size
                .map(|value| value.to_bits().to_string())
                .unwrap_or_else(|| "none".to_string()),
            content_scale,
            background
                .map(super::background_fingerprint)
                .unwrap_or_else(|| "transparent".to_string()),
            Self::SURFACE_RENDERER_TOKEN,
        )
    }
}
