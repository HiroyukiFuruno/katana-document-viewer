#[path = "frame_score_visual_reference.rs"]
mod reference;
#[path = "frame_score_visual_support.rs"]
mod support;

use super::frame_surface_dump::{SurfaceDump, SurfaceDumpImage};
use super::frame_surface_similarity::SurfaceParityScorer;
use std::path::Path;

use reference::ReferenceSurface;
use support::{StorybookSurface, assert_no_overlay_controls};
const VISUAL_SCORE_THRESHOLD: u8 = 95;
const SURFACE_WIDTH: usize = 1280;
const PREVIEW_HEIGHT: f32 = 20_000.0;
const KATANA_REFERENCE_PREVIEW_FONT_SIZE: u16 = 24;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
const KATANA_EXPORT_PNG_REFERENCE: &str =
    "assets/reference/katana/export_png/sample-linux-x86_64.png";
#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
const KATANA_EXPORT_PNG_REFERENCE: &str = "assets/reference/katana/export_png/sample.png";

#[test]
fn storybook_score_visual_uses_katana_export_png_reference()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = ReferenceSurface::load(KATANA_EXPORT_PNG_REFERENCE)?;
    reference.assert_readable_foreground();
    let candidate = StorybookSurface::render_native_export("katana/sample.md")?;
    let report = SurfaceParityScorer::report_with_dimensions(
        &reference.rgba,
        &candidate.rgba,
        reference.width as usize,
        reference.height as usize,
        candidate.width as usize,
        candidate.height as usize,
    );
    if let Ok(directory) = std::env::var("KDV_STORYBOOK_SCORE_DUMP_DIR") {
        SurfaceDump::write_pair(
            Path::new(&directory),
            "katana/sample.md",
            SurfaceDumpImage::new(
                &reference.rgba,
                reference.width as usize,
                reference.height as usize,
            ),
            SurfaceDumpImage::new(
                &candidate.rgba,
                candidate.width as usize,
                candidate.height as usize,
            ),
        )?;
    }

    assert!(
        report.score >= VISUAL_SCORE_THRESHOLD,
        "storybook visual_score is {}/{}; average={} content={} dimension={} row={} ref_to_candidate_row={} candidate_to_reference_row={} loss_bands={:?} reference={}x{} candidate={}x{}",
        report.score,
        VISUAL_SCORE_THRESHOLD,
        report.average_score,
        report.content_score,
        report.dimension_score,
        report.row_score,
        report.reference_to_candidate_row_score,
        report.candidate_to_reference_row_score,
        report.reference_row_loss_bands,
        reference.width,
        reference.height,
        candidate.width,
        candidate.height
    );
    Ok(())
}

#[test]
fn storybook_score_export_surface_excludes_overlay_controls()
-> Result<(), Box<dyn std::error::Error>> {
    let diagrams = StorybookSurface::render_scene("katana/sample_diagrams.md")?;
    assert_no_overlay_controls(diagrams.tree.root(), "katana/sample_diagrams.md");

    let code_blocks = StorybookSurface::render_scene("katana/sample_basic.md")?;
    assert_no_overlay_controls(code_blocks.tree.root(), "katana/sample_basic.md");
    Ok(())
}
