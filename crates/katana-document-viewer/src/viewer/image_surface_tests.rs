use super::{
    VIEWER_DIAGRAM_DISPLAY_MAX_WIDTH, VIEWER_DIAGRAM_DISPLAY_SCALE, ViewerImageSurface,
    ViewerImageSurfaceError, ViewerImageSurfaceFactory,
};
use crate::{
    ArtifactBytes, ArtifactDiagnostics, ArtifactFactory, ArtifactFormat, ArtifactId, DocumentId,
    SourceRevision,
};
use image::ImageEncoder;
use image::codecs::png::PngEncoder;

const RED_PIXEL_RGBA: [u8; 4] = [u8::MAX, 0, 0, u8::MAX];

#[path = "image_surface_decode_tests.rs"]
mod decode_tests;
#[path = "image_surface_invalid_encoding_tests.rs"]
mod invalid_encoding_tests;
#[path = "image_surface_raster_tests.rs"]
mod raster_tests;
#[path = "image_surface_support.rs"]
mod support;
#[path = "image_surface_svg_scale_tests.rs"]
mod svg_scale_tests;
use support::assert_near;
use support::background_surface;
use support::{
    antialias_edge_svg, direct_fixture, encode_png, image_artifact, large_svg, math_svg,
};
use support::{odd_width_svg, oversized_svg, svg, wide_svg};
