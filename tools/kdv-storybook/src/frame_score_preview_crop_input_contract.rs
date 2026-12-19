use super::render::{assert_preview_crop_score, workspace_root};
pub(super) use crate::canvas::{Canvas, SurfaceArea};
pub(super) use crate::catalog::StorybookFixture;
pub(super) use crate::palette::StorybookPalette;
pub(super) use crate::preview::PreviewBuilder;
pub(super) use crate::preview_theme_bridge::KucThemeBridge;
pub(super) use katana_document_viewer::{
    ViewerInteractionConfig, ViewerTypographyConfig, ViewerViewport,
};
pub(super) use katana_ui_core::render_model::{UiImageSurfaceRenderPlan, UiNode};
pub(super) use std::path::{Path, PathBuf};
pub(super) const VISUAL_SCORE_THRESHOLD: u8 = 95;
pub(super) const SURFACE_WIDTH: usize = 1280;
pub(super) const CROP_HEIGHT: usize = 2400;
pub(super) const PREVIEW_FONT_SIZE: u16 = 14;
pub(super) const KATANA_REFERENCE_CROP_PHYSICAL_WIDTH: usize = 2374;
pub(super) const KATANA_REFERENCE_CROP_PHYSICAL_HEIGHT: usize = 4450;
pub(super) const KATANA_REFERENCE_DEVICE_SCALE: f32 = 2.0;
pub(super) const LEGACY_SCORE_RENDER_SCALE: f32 =
    KATANA_REFERENCE_CROP_PHYSICAL_WIDTH as f32 / SURFACE_WIDTH as f32;
pub(super) const KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH: usize = 1187;
pub(super) const KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT: usize = 2225;
pub(super) const KATANA_PREVIEW_CROP_MACOS_REFERENCE: &str =
    "assets/reference/katana/preview_crops/sample-top.png";
pub(super) const KATANA_PREVIEW_CROP_LINUX_X64_REFERENCE: &str =
    "assets/reference/katana/preview_crops/sample-top-linux-x86_64.png";
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
pub(super) const KATANA_PREVIEW_CROP_REFERENCE: &str = KATANA_PREVIEW_CROP_LINUX_X64_REFERENCE;
#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
pub(super) const KATANA_PREVIEW_CROP_REFERENCE: &str = KATANA_PREVIEW_CROP_MACOS_REFERENCE;
#[cfg(not(target_os = "linux"))]
pub(super) const KATANA_SAMPLE_DIAGRAMS_CROP_REFERENCE: &str =
    "assets/reference/katana/preview_crops/sample-diagrams-top.png";
#[cfg(target_os = "linux")]
pub(super) const KATANA_SAMPLE_DIAGRAMS_CROP_REFERENCE: &str =
    "assets/reference/katana/preview_crops/sample-diagrams-top-linux.png";
#[cfg(not(target_os = "linux"))]
pub(super) const KATANA_SAMPLE_DIAGRAMS_TALL_REFERENCE: &str =
    "assets/reference/katana/preview_crops/sample-diagrams-tall.png";
#[cfg(target_os = "linux")]
pub(super) const KATANA_SAMPLE_DIAGRAMS_TALL_REFERENCE: &str =
    "assets/reference/katana/preview_crops/sample-diagrams-tall-linux.png";
#[cfg(not(target_os = "linux"))]
pub(super) const GANTT_WINDOW: std::ops::Range<usize> = 2_400..2_630;
#[cfg(target_os = "linux")]
pub(super) const GANTT_WINDOW: std::ops::Range<usize> = 2_350..2_570;
#[cfg(not(target_os = "linux"))]
pub(super) const GANTT_BOTTOM_ROWS: std::ops::Range<usize> = 2_568..2_584;
#[cfg(target_os = "linux")]
pub(super) const GANTT_BOTTOM_ROWS: std::ops::Range<usize> = 2_500..2_516;
pub(super) fn assert_current_preview_crop_score(
    fixture: &str,
    dark: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let paths = current_crop_input_paths()?;
    verify_current_crop_provenance(&paths, fixture)?;
    let crop_path = paths[1].to_str().ok_or("crop path must be valid UTF-8")?;
    assert_preview_crop_score(
        crop_path,
        fixture,
        &format!("current-{fixture}-preview-crop"),
        dark,
        VISUAL_SCORE_THRESHOLD,
    )
}
pub(super) fn current_crop_input_paths() -> Result<[PathBuf; 4], Box<dyn std::error::Error>> {
    let mut paths = Vec::new();
    for name in [
        "KDV_CURRENT_CROP_MANIFEST",
        "KDV_CURRENT_CROP_PNG",
        "KDV_CURRENT_CROP_FULL_PNG",
        "KDV_CURRENT_CROP_GEOMETRY",
    ] {
        let path = std::env::var_os(name).ok_or_else(|| format!("required input: {name}"))?;
        paths.push(PathBuf::from(path));
    }
    paths
        .try_into()
        .map_err(|_| "expected four explicit inputs".into())
}
pub(super) fn verify_current_crop_provenance(
    paths: &[PathBuf; 4],
    fixture: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let verifier = workspace_root()?.join("scripts/feasibility/verify-current-preview-crop.py");
    let output = std::process::Command::new("python3")
        .arg("-B")
        .arg(verifier)
        .arg("--manifest")
        .arg(&paths[0])
        .arg("--crop")
        .arg(&paths[1])
        .arg("--full")
        .arg(&paths[2])
        .arg("--geometry")
        .arg(&paths[3])
        .args(["--expected-fixture", fixture])
        .output()?;
    if !output.status.success() {
        return Err(format!(
            "current crop provenance failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    // IHDRとhashだけでは画像データ破損を検出できないため、fullも採点前に実画素まで読む。
    for (lane, path) in ["crop", "full"].into_iter().zip(&paths[1..=2]) {
        let input = std::fs::File::open(path)?;
        let image = image::ImageReader::with_format(
            std::io::BufReader::new(input),
            image::ImageFormat::Png,
        )
        .decode()
        .map_err(|error| format!("current {lane} PNG pixel decode failed: {error}"))?;
        drop(image.into_rgba8());
    }
    Ok(())
}
pub(super) struct CurrentPngFixture {
    pub(super) _directory: tempfile::TempDir,
    pub(super) paths: [PathBuf; 4],
}
pub(super) fn current_png_fixture(
    lane: &str,
    corruption: &str,
) -> Result<CurrentPngFixture, Box<dyn std::error::Error>> {
    current_png_fixture_for("katana/sample_diagrams.md", lane, corruption)
}
pub(super) fn current_png_fixture_for(
    fixture: &str,
    lane: &str,
    corruption: &str,
) -> Result<CurrentPngFixture, Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let output = std::process::Command::new("python3")
        .args([
            "-B",
            "-c",
            "import sys; from pathlib import Path; sys.path.insert(0, sys.argv[1]); from test_current_preview_crop import write_native_fixture; write_native_fixture(Path(sys.argv[2]), sys.argv[3], sys.argv[4], sys.argv[5])",
        ])
        .arg(workspace_root()?.join("scripts/feasibility"))
        .arg(directory.path())
        .args([lane, corruption, fixture])
        .output()?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned().into());
    }
    let paths = ["manifest.json", "crop.png", "full.png", "geometry.json"]
        .map(|name| directory.path().join(name));
    Ok(CurrentPngFixture {
        _directory: directory,
        paths,
    })
}
pub(super) fn reject_corrupt_current_png(
    corruption: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    for lane in ["full", "crop"] {
        let fixture = current_png_fixture(lane, corruption)?;
        let paths = &fixture.paths;
        let before = paths
            .iter()
            .map(std::fs::read)
            .collect::<Result<Vec<_>, _>>()?;
        let result = verify_current_crop_provenance(paths, "katana/sample_diagrams.md");
        assert!(
            result.is_err(),
            "rehashed {lane} {corruption} PNG must be rejected before scoring"
        );
        let error = result.err().ok_or("expected a PNG decoding failure")?;
        assert!(
            error
                .to_string()
                .contains(&format!("current {lane} PNG pixel decode failed:")),
            "corrupt image must fail actual PNG decoding, not a declaration mismatch: {error}"
        );
        let after = paths
            .iter()
            .map(std::fs::read)
            .collect::<Result<Vec<_>, _>>()?;
        assert_eq!(before, after, "evaluation must preserve explicit inputs");
    }
    Ok(())
}
