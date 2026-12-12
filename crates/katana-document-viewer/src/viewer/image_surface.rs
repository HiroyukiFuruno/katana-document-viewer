use crate::artifact::ArtifactFormat;
use thiserror::Error;

pub const VIEWER_DIAGRAM_DISPLAY_SCALE: f32 = 1.0;
pub const VIEWER_DIAGRAM_DISPLAY_MAX_WIDTH: u32 = 1264;

#[path = "image_surface_cache.rs"]
mod image_surface_cache;
#[path = "image_surface_factory.rs"]
mod image_surface_factory;
#[path = "image_surface_svg_factory.rs"]
mod image_surface_svg_factory;
#[path = "image_surface_types.rs"]
mod image_surface_types;

pub use image_surface_types::ViewerImageSurface;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ViewerImageSurfaceError {
    #[error("unsupported viewer image format: {0:?}")]
    UnsupportedFormat(ArtifactFormat),
    #[error("SVG artifact is not UTF-8")]
    InvalidSvgEncoding,
    #[error("SVG artifact cannot be rasterized")]
    InvalidSvg,
    #[error("image artifact cannot be decoded: {0}")]
    InvalidRaster(String),
}

pub struct ViewerImageSurfaceFactory;

#[cfg(test)]
#[path = "image_surface_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "image_surface_cache_tests.rs"]
mod cache_tests;
