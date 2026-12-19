use super::frame_surface_dump::{SurfaceDump, SurfaceDumpImage};
use super::frame_surface_similarity::SurfaceParityScorer;
use crate::canvas::{Canvas, SurfaceArea};
use crate::catalog::StorybookFixture;
use crate::palette::StorybookPalette;
use crate::preview::PreviewBuilder;
use crate::preview_theme_bridge::KucThemeBridge;
use katana_document_viewer::{ViewerInteractionConfig, ViewerTypographyConfig, ViewerViewport};
use katana_ui_core::render_model::{UiImageSurfaceRenderPlan, UiNode};
use std::path::{Path, PathBuf};

const VISUAL_SCORE_THRESHOLD: u8 = 95;
const SURFACE_WIDTH: usize = 1280;
const CROP_HEIGHT: usize = 2400;
const PREVIEW_FONT_SIZE: u16 = 14;
const KATANA_REFERENCE_CROP_PHYSICAL_WIDTH: usize = 2374;
const KATANA_REFERENCE_CROP_PHYSICAL_HEIGHT: usize = 4450;
const KATANA_REFERENCE_DEVICE_SCALE: f32 = 2.0;
const LEGACY_SCORE_RENDER_SCALE: f32 =
    KATANA_REFERENCE_CROP_PHYSICAL_WIDTH as f32 / SURFACE_WIDTH as f32;
const KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH: usize = 1187;
const KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT: usize = 2225;
const KATANA_PREVIEW_CROP_MACOS_REFERENCE: &str =
    "assets/reference/katana/preview_crops/sample-top.png";
const KATANA_PREVIEW_CROP_LINUX_X64_REFERENCE: &str =
    "assets/reference/katana/preview_crops/sample-top-linux-x86_64.png";
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
const KATANA_PREVIEW_CROP_REFERENCE: &str = KATANA_PREVIEW_CROP_LINUX_X64_REFERENCE;
#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
const KATANA_PREVIEW_CROP_REFERENCE: &str = KATANA_PREVIEW_CROP_MACOS_REFERENCE;

#[cfg(not(target_os = "linux"))]
const KATANA_SAMPLE_DIAGRAMS_CROP_REFERENCE: &str =
    "assets/reference/katana/preview_crops/sample-diagrams-top.png";
#[cfg(target_os = "linux")]
const KATANA_SAMPLE_DIAGRAMS_CROP_REFERENCE: &str =
    "assets/reference/katana/preview_crops/sample-diagrams-top-linux.png";
#[cfg(not(target_os = "linux"))]
const KATANA_SAMPLE_DIAGRAMS_TALL_REFERENCE: &str =
    "assets/reference/katana/preview_crops/sample-diagrams-tall.png";
#[cfg(target_os = "linux")]
const KATANA_SAMPLE_DIAGRAMS_TALL_REFERENCE: &str =
    "assets/reference/katana/preview_crops/sample-diagrams-tall-linux.png";
#[cfg(not(target_os = "linux"))]
const GANTT_WINDOW: std::ops::Range<usize> = 2_400..2_630;
#[cfg(target_os = "linux")]
const GANTT_WINDOW: std::ops::Range<usize> = 2_350..2_570;
#[cfg(not(target_os = "linux"))]
const GANTT_BOTTOM_ROWS: std::ops::Range<usize> = 2_568..2_584;
#[cfg(target_os = "linux")]
const GANTT_BOTTOM_ROWS: std::ops::Range<usize> = 2_500..2_516;

// producerの実artifactはCIへ暗黙代入せず、専用入口で四つの入力を必ず指定する。
#[test]
#[ignore = "requires explicit immutable KatanA crop/full/geometry/manifest inputs"]
fn storybook_current_katana_diagrams_crop_visual_score() -> Result<(), Box<dyn std::error::Error>> {
    assert_current_preview_crop_score("katana/sample_diagrams.md", true)
}

#[test]
#[ignore = "requires explicit immutable KatanA crop/full/geometry/manifest inputs"]
fn storybook_current_katana_sample_crop_visual_score() -> Result<(), Box<dyn std::error::Error>> {
    assert_current_preview_crop_score("katana/sample.md", false)
}

fn assert_current_preview_crop_score(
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

fn current_crop_input_paths() -> Result<[PathBuf; 4], Box<dyn std::error::Error>> {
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

fn verify_current_crop_provenance(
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

struct CurrentPngFixture {
    _directory: tempfile::TempDir,
    paths: [PathBuf; 4],
}

fn current_png_fixture(
    lane: &str,
    corruption: &str,
) -> Result<CurrentPngFixture, Box<dyn std::error::Error>> {
    current_png_fixture_for("katana/sample_diagrams.md", lane, corruption)
}

fn current_png_fixture_for(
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

fn reject_corrupt_current_png(corruption: &str) -> Result<(), Box<dyn std::error::Error>> {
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

#[test]
fn current_typography_crop_provenance_accepts_decodable_pngs()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = current_png_fixture_for("katana/sample.md", "full", "none")?;
    let before = fixture
        .paths
        .iter()
        .map(std::fs::read)
        .collect::<Result<Vec<_>, _>>()?;
    verify_current_crop_provenance(&fixture.paths, "katana/sample.md")?;
    let after = fixture
        .paths
        .iter()
        .map(std::fs::read)
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(before, after);
    Ok(())
}

#[test]
fn current_crop_provenance_rejects_fixture_mismatch() -> Result<(), Box<dyn std::error::Error>> {
    for (declared, expected) in [
        ("katana/sample.md", "katana/sample_diagrams.md"),
        ("katana/sample_diagrams.md", "katana/sample.md"),
    ] {
        let fixture = current_png_fixture_for(declared, "full", "none")?;
        let before = fixture
            .paths
            .iter()
            .map(std::fs::read)
            .collect::<Result<Vec<_>, _>>()?;
        let result = verify_current_crop_provenance(&fixture.paths, expected);
        let error = result.err().ok_or("fixture mismatch must be rejected")?;
        assert!(
            error
                .to_string()
                .contains("does not match the scorer fixture"),
            "expected explicit fixture rejection: {error}"
        );
        let after = fixture
            .paths
            .iter()
            .map(std::fs::read)
            .collect::<Result<Vec<_>, _>>()?;
        assert_eq!(before, after, "evaluation must preserve explicit inputs");
    }
    Ok(())
}

#[test]
fn current_crop_provenance_accepts_decodable_pngs() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = current_png_fixture("full", "none")?;
    let paths = &fixture.paths;
    let before = paths
        .iter()
        .map(std::fs::read)
        .collect::<Result<Vec<_>, _>>()?;
    verify_current_crop_provenance(paths, "katana/sample_diagrams.md")?;
    let after = paths
        .iter()
        .map(std::fs::read)
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(before, after);
    Ok(())
}

#[test]
fn current_crop_provenance_rejects_header_only_pngs() -> Result<(), Box<dyn std::error::Error>> {
    reject_corrupt_current_png("header-only")
}

#[test]
fn current_crop_provenance_rejects_idat_crc_corruption() -> Result<(), Box<dyn std::error::Error>> {
    reject_corrupt_current_png("crc")
}

#[test]
fn current_crop_provenance_rejects_rehashed_zlib_corruption()
-> Result<(), Box<dyn std::error::Error>> {
    reject_corrupt_current_png("zlib")
}

#[test]
fn storybook_score_visual_uses_katana_preview_crop_reference()
-> Result<(), Box<dyn std::error::Error>> {
    assert_preview_crop_score(
        KATANA_PREVIEW_CROP_REFERENCE,
        "katana/sample.md",
        "katana/sample.md-preview-crop",
        false,
        VISUAL_SCORE_THRESHOLD,
    )
}

#[test]
fn storybook_score_visual_uses_katana_sample_diagrams_crop_reference()
-> Result<(), Box<dyn std::error::Error>> {
    assert_preview_crop_score(
        KATANA_SAMPLE_DIAGRAMS_CROP_REFERENCE,
        "katana/sample_diagrams.md",
        "katana/sample_diagrams.md-preview-crop",
        true,
        VISUAL_SCORE_THRESHOLD,
    )
}

#[test]
fn sample_table_uses_preview_theme_backgrounds() -> Result<(), Box<dyn std::error::Error>> {
    fn find_table(node: &UiNode) -> Option<&UiNode> {
        if node.kind() == katana_ui_core::render_model::UiNodeKind::Grid
            && node
                .props()
                .grid
                .cells
                .first()
                .is_some_and(|cell| cell.text == "Feature")
        {
            return Some(node);
        }
        node.children().iter().find_map(find_table)
    }
    let scene = PreviewCrop::render_score_scene_for_viewport("katana/sample.md", 748, 792, true)?;
    let table = find_table(scene.tree.root()).ok_or("sample table missing")?;
    let color = |name| -> Result<String, Box<dyn std::error::Error>> {
        let [red, green, blue, _] = scene.theme.color(name).ok_or("theme color missing")?;
        Ok(format!("#{red:02x}{green:02x}{blue:02x}"))
    };
    assert_eq!(
        Some(color("table-header-background")?.as_str()),
        table.props().grid.cells[0].appearance.fill_color.as_deref()
    );
    assert_eq!(
        Some(color("table-even-row-background")?.as_str()),
        table.props().grid.cells[6].appearance.fill_color.as_deref()
    );
    Ok(())
}

#[test]
fn table_header_pixels_follow_target_positions() -> Result<(), Box<dyn std::error::Error>> {
    let scene = PreviewCrop::render_score_scene_for_viewport("katana/sample.md", 748, 792, true)?;
    let target = |needle: &str| {
        scene
            .targets
            .iter()
            .find(|target| target.source.raw.text.contains(needle))
            .ok_or_else(|| format!("target missing: {needle}"))
    };
    let basic = target("Feature | Status | Notes")?;
    let single = target("| Header |")?;
    let scroll_y = (basic.rect.y - 20.0).max(0.0);
    let mut canvas = Canvas::new_scaled_with_raster_scale(
        748,
        792,
        2.0,
        2.0,
        StorybookPalette::new(true).preview_background(),
    );
    KucThemeBridge::document_host_with_typography(scene.theme.clone(), scene.document_typography)
        .render(
            &mut canvas,
            scene.tree.root(),
            SurfaceArea {
                x: 0,
                y: 0,
                width: 748,
                height: 792,
                scroll_y,
            },
        );
    let [red, green, blue, _] = scene
        .theme
        .color("table-header-background")
        .ok_or("theme missing")?;
    let color = (u32::from(red) << 16) | (u32::from(green) << 8) | u32::from(blue);
    let target_end =
        ((single.rect.y - scroll_y + single.rect.height).max(0.0) * 2.0).ceil() as usize;
    let occupied = canvas
        .pixels()
        .chunks(canvas.width())
        .take(target_end)
        .map(|row| {
            row.iter()
                .filter(|pixel| **pixel & 0x00ff_ffff == color)
                .count()
                > 300
        });
    let starts = stable_table_header_fill_starts(occupied);
    assert_eq!(
        starts.len(),
        3,
        "the three table headers must be visible: {starts:?}"
    );
    let pixel_gap = (starts[2] - starts[0]) as f32;
    let planned_gap = (single.rect.y - basic.rect.y) * 2.0;
    assert!(
        (pixel_gap - planned_gap).abs() <= 2.0,
        "table header pixels must follow target positions: {pixel_gap} vs {planned_gap}, bands={starts:?}, targets=({}, {})",
        basic.rect.y,
        single.rect.y
    );
    Ok(())
}

fn stable_table_header_fill_starts(rows: impl Iterator<Item = bool>) -> Vec<usize> {
    let mut starts = Vec::new();
    let mut run_start = None;
    let mut last_end = None;
    for (y, occupied) in rows.chain(std::iter::once(false)).enumerate() {
        if occupied {
            run_start.get_or_insert(y);
        } else if let Some(start) = run_start.take()
            && y - start >= 3
        {
            if last_end.is_none_or(|end| start - end > 4) {
                starts.push(start);
            }
            last_end = Some(y - 1);
        }
    }
    starts
}

fn linux_reference_table_gap() -> Result<f32, Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(
        "assets/reference/katana/preview_crops/table-positions-linux-scale1.png",
    )?;
    let rows = reference.rgba.chunks(reference.width * 4).map(|row| {
        row.as_chunks::<4>()
            .0
            .iter()
            .filter(|pixel| pixel[..3] == [32, 45, 57])
            .count()
            > 100
    });
    let starts = stable_table_header_fill_starts(rows);
    if starts.len() < 3 {
        return Err(format!("Linux reference table headers missing: {starts:?}").into());
    }
    Ok((starts[2] - starts[0]) as f32)
}

#[test]
fn linux_table_reference_records_the_expected_gap() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(linux_reference_table_gap()?, 434.0);
    Ok(())
}

#[test]
fn table_header_fill_detection_ignores_single_row_before_border() {
    let rows = [
        false, true, false, false, true, true, true, true, false, false, false, false, false, true,
        true, true,
    ];
    assert_eq!(
        vec![4, 13],
        stable_table_header_fill_starts(rows.into_iter())
    );
}

#[test]
fn heading_before_table_preserves_the_planned_vertical_spacing()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = PreviewCrop::render_score_scene_for_viewport(
        "katana/sample.md",
        KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH,
        KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT,
        false,
    )?;
    let target = |needle: &str| {
        scene
            .targets
            .iter()
            .find(|target| target.source.raw.text.contains(needle))
            .ok_or_else(|| format!("target missing: {needle}"))
    };
    let basic_heading = target("5.1 Basic Table")?;
    let basic_table = target("Feature | Status | Notes")?;
    let single_heading = target("5.3 Single Row Table")?;
    let single_table = target("| Header |")?;
    // 同じフォント・倍率の独立 KatanA 参照に合わせ、許容幅は変えない。
    #[cfg(target_os = "linux")]
    let reference_gap = {
        assert!(
            [
                "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
                "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
                "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
            ]
            .iter()
            .any(|path| std::path::Path::new(path).is_file()),
            "Linux table reference requires Noto Sans CJK"
        );
        linux_reference_table_gap()?
    };
    #[cfg(not(target_os = "linux"))]
    let reference_gap = 447.0;
    let measured_gap = single_table.rect.y - basic_table.rect.y;
    assert!(
        (measured_gap - reference_gap).abs() <= 1.0,
        "table gap {measured_gap} differs from reference {reference_gap}"
    );
    assert!(
        basic_heading.rect.y + basic_heading.rect.height <= basic_table.rect.y,
        "5.1 heading must not overlap its table"
    );
    assert!(
        basic_table.rect.y + basic_table.rect.height <= single_heading.rect.y,
        "basic table must precede the 5.3 heading"
    );
    assert!(
        single_heading.rect.y + single_heading.rect.height <= single_table.rect.y,
        "5.3 heading must not overlap its table"
    );
    Ok(())
}

#[test]
fn wrapped_heading_before_table_keeps_all_rendered_lines() -> Result<(), Box<dyn std::error::Error>>
{
    let dir = tempfile::tempdir()?;
    let heading = "A long heading with several words that wraps across several lines when the viewport is narrow";
    let measure = |filename: &str,
                   heading: &str,
                   with_table: bool|
     -> Result<f32, Box<dyn std::error::Error>> {
        let path = dir.path().join(filename);
        let contents = if with_table {
            format!(
                "## {heading}\n\n| Name |\n| --- |\n| Value |\n\n```mermaid\ngraph TD\nA --> B\n```\n"
            )
        } else {
            format!("## {heading}\n\nParagraph.\n")
        };
        std::fs::write(&path, contents)?;
        let fixture = StorybookFixture {
            label: filename.to_owned(),
            path,
        };
        let scene = PreviewBuilder::default().build_with_typography_and_interaction(
            &fixture,
            ViewerViewport {
                width: 240.0,
                height: 600.0,
            },
            false,
            ViewerTypographyConfig {
                preview_font_size: PREVIEW_FONT_SIZE,
            },
            score_visual_interaction(),
        )?;
        let target = scene
            .targets
            .iter()
            .find(|target| target.source.raw.text.contains(heading))
            .ok_or("heading target missing")?;
        if with_table {
            let table = scene
                .targets
                .iter()
                .find(|item| item.source.raw.text.contains("| Name |"))
                .ok_or("table target missing")?;
            let diagram = scene
                .targets
                .iter()
                .find(|item| item.source.raw.text.contains("graph TD"))
                .ok_or("diagram target missing")?;
            assert!(
                table.rect.y >= target.rect.y + target.rect.height,
                "table must follow all wrapped heading lines"
            );
            assert!(
                diagram.rect.y >= table.rect.y + table.rect.height,
                "diagram must follow the table after heading height correction"
            );
            assert!(
                scene.scroll_redraw_sensitive_rects.contains(&table.rect),
                "scroll redraw sensitivity must use the rendered table position"
            );
            fn find_scroll(node: &UiNode) -> Option<&UiNode> {
                if node.kind() == katana_ui_core::render_model::UiNodeKind::ScrollArea {
                    return Some(node);
                }
                node.children().iter().find_map(find_scroll)
            }
            let scroll = find_scroll(scene.tree.root()).ok_or("scroll area missing")?;
            assert!(
                scroll.props().scroll_area.content_height as f32
                    >= table.rect.y + table.rect.height,
                "scroll extent must include the final table"
            );
        } else {
            let paragraph = scene
                .targets
                .iter()
                .find(|item| item.source.raw.text.contains("Paragraph."))
                .ok_or("paragraph target missing")?;
            assert!(
                paragraph.rect.y >= target.rect.y + target.rect.height,
                "paragraph must follow all wrapped heading lines"
            );
        }
        Ok(target.rect.height)
    };
    let single_line_height = measure("single-line.md", "Short heading", false)?;
    let natural_height = measure("without-table.md", heading, false)?;
    let before_table_height = measure("with-table.md", heading, true)?;
    assert!(
        natural_height > single_line_height,
        "fixture must produce a multiline heading: {natural_height} vs {single_line_height}"
    );
    assert_eq!(
        natural_height, before_table_height,
        "table must not clip the preceding heading"
    );
    let short_japanese_heading =
        "短い日本語見出しでも狭い表示幅なら自然に複数行へ折り返されることを確認する回帰用文言";
    assert!(short_japanese_heading.chars().count() < 64);
    let short_japanese_height =
        measure("short-japanese-heading.md", short_japanese_heading, false)?;
    assert!(
        short_japanese_height > single_line_height,
        "short Japanese heading must wrap at the narrow viewport: {short_japanese_height} vs {single_line_height}"
    );
    Ok(())
}

#[test]
fn final_wrapped_heading_keeps_its_natural_height() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let build = |filename: &str, heading: &str| {
        let path = dir.path().join(filename);
        std::fs::write(&path, format!("## {heading}\n"))?;
        let fixture = StorybookFixture {
            label: filename.to_owned(),
            path,
        };
        PreviewBuilder::default().build_with_typography_and_interaction(
            &fixture,
            ViewerViewport {
                width: 240.0,
                height: 600.0,
            },
            false,
            ViewerTypographyConfig {
                preview_font_size: PREVIEW_FONT_SIZE,
            },
            score_visual_interaction(),
        )
    };
    let short = build("final-short.md", "Short heading")?;
    let long = build(
        "final-long.md",
        "短い日本語見出しでも狭い表示幅なら自然に複数行へ折り返されることを確認する回帰用文言",
    )?;
    let short_height = short
        .targets
        .first()
        .ok_or("short heading target missing")?
        .rect
        .height;
    let long_target = long.targets.first().ok_or("long heading target missing")?;
    assert!(
        long_target.rect.height > short_height,
        "final wrapped heading must keep natural height: {} vs {}",
        long_target.rect.height,
        short_height
    );
    Ok(())
}

#[test]
fn empty_heading_does_not_abort_following_content() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("empty-heading.md");
    std::fs::write(&path, "##\n\nParagraph after an empty heading.\n")?;
    let fixture = StorybookFixture {
        label: "empty-heading.md".to_owned(),
        path,
    };
    let scene = PreviewBuilder::default().build_with_typography_and_interaction(
        &fixture,
        ViewerViewport {
            width: 240.0,
            height: 600.0,
        },
        false,
        ViewerTypographyConfig {
            preview_font_size: PREVIEW_FONT_SIZE,
        },
        score_visual_interaction(),
    )?;
    assert!(
        scene
            .targets
            .iter()
            .any(|target| target.source.raw.text.contains("Paragraph after"))
    );
    Ok(())
}

#[test]
fn multiple_headings_keep_following_paragraphs_and_scroll_extent()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("headings.md");
    std::fs::write(
        &path,
        "# First heading\n\nFirst paragraph.\n\n# Second heading\n\nSecond paragraph.\n\n# Third heading\n\nFinal paragraph.\n",
    )?;
    let fixture = StorybookFixture {
        label: "headings.md".to_owned(),
        path,
    };
    let scene = PreviewBuilder::default().build_with_typography_and_interaction(
        &fixture,
        ViewerViewport {
            width: 400.0,
            height: 120.0,
        },
        false,
        ViewerTypographyConfig {
            preview_font_size: PREVIEW_FONT_SIZE,
        },
        score_visual_interaction(),
    )?;
    let mut previous_bottom = 0.0;
    for text in [
        "# First heading",
        "First paragraph.",
        "# Second heading",
        "Second paragraph.",
        "# Third heading",
        "Final paragraph.",
    ] {
        let target = scene
            .targets
            .iter()
            .find(|target| target.source.raw.text.starts_with(text))
            .ok_or_else(|| format!("missing target: {text}"))?;
        assert!(
            target.rect.y >= previous_bottom,
            "{text} overlaps the preceding block"
        );
        previous_bottom = target.rect.y + target.rect.height;
    }
    fn find_scroll(node: &UiNode) -> Option<&UiNode> {
        if node.kind() == katana_ui_core::render_model::UiNodeKind::ScrollArea {
            return Some(node);
        }
        node.children().iter().find_map(find_scroll)
    }
    let scroll = find_scroll(scene.tree.root()).ok_or("scroll area missing")?;
    assert!(scroll.props().scroll_area.content_height as f32 >= previous_bottom);
    Ok(())
}

#[test]
fn heading_hover_preserves_hit_geometry_and_paragraph() -> Result<(), Box<dyn std::error::Error>> {
    let scene = PreviewCrop::render_score_scene_for_viewport(
        "katana/sample.md",
        KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH,
        KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT,
        false,
    )?;
    let heading = scene
        .targets
        .iter()
        .find(|target| target.source.raw.text.starts_with("# 🧪 KatanA"))
        .ok_or("missing sample heading")?;
    let paragraph = scene
        .targets
        .iter()
        .find(|target| {
            target
                .source
                .raw
                .text
                .starts_with("This document is a comprehensive")
        })
        .ok_or("missing sample paragraph")?;
    assert_eq!(0.0, heading.rect.x);
    assert_eq!(32.0, heading.rect.height);
    let hovered = scene
        .tree
        .with_hover_surface_for_node_id(Some(&heading.node_id.0.as_str().into()));
    let hits = KucThemeBridge::document_host(scene.theme.clone(), scene.typography)
        .document_node_hits(
            hovered.root(),
            katana_ui_core_storybook::UiTreeRenderArea {
                x: 0,
                y: 0,
                width: KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH,
                height: KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT,
                scroll_y: 0.0,
            },
        );
    let paragraph_hit = hits
        .iter()
        .find(|hit| {
            hit.semantic_node_id
                .as_ref()
                .is_some_and(|id| id.as_str() == paragraph.node_id.0)
        })
        .ok_or("hover must retain the paragraph hit")?;
    assert_eq!(paragraph.rect.y as usize, paragraph_hit.rect.y);
    Ok(())
}

#[test]
fn sample_heading_uses_regular_preview_spans() -> Result<(), Box<dyn std::error::Error>> {
    let scene = PreviewCrop::render_score_scene("katana/sample.md", true)?;
    let heading = find_text_node(scene.tree.root(), "KatanA Rendering")
        .ok_or("sample heading text node must be present")?;
    assert_eq!("heading", heading.props().text.role);
    assert!(
        heading
            .props()
            .text
            .spans
            .iter()
            .all(|span| !span.style.bold),
        "ordinary Markdown heading must not acquire bold inline spans: {:?}",
        heading.props().text.spans
    );
    Ok(())
}

#[test]
fn storybook_heading_targets_and_hits_share_document_host_geometry()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = PreviewCrop::render_score_scene_for_viewport(
        "katana/sample.md",
        KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH,
        KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT,
        false,
    )?;
    let hits = KucThemeBridge::document_host_with_typography(
        scene.theme.clone(),
        scene.document_typography,
    )
    .document_node_hits(
        scene.tree.root(),
        katana_ui_core_storybook::UiTreeRenderArea {
            x: 0,
            y: 0,
            width: KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH,
            height: KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT,
            scroll_y: 0.0,
        },
    );
    for text in ["H1 Heading", "H2 Heading", "H3 Heading"] {
        let target = scene
            .targets
            .iter()
            .find(|target| target.source.raw.text.contains(text))
            .ok_or_else(|| format!("missing target for {text}"))?;
        let hit = hits
            .iter()
            .find(|hit| {
                hit.semantic_node_id
                    .as_ref()
                    .is_some_and(|node_id| node_id.as_str() == target.node_id.0)
            })
            .ok_or_else(|| format!("missing host hit for {text}"))?;
        assert_eq!(target.rect.x as usize, hit.rect.x, "{text} hit x");
        assert_eq!(target.rect.y as usize, hit.rect.y, "{text} hit y");
        assert_eq!(
            target.rect.width as usize, hit.rect.width,
            "{text} hit width"
        );
        assert_eq!(
            target.rect.height as usize, hit.rect.height,
            "{text} hit height"
        );
    }
    Ok(())
}

#[test]
fn storybook_preview_crop_score_uses_scaled_canvas_pixels() -> Result<(), Box<dyn std::error::Error>>
{
    let scaled = PreviewCrop::render_storybook_top_score_crop_info("katana/sample.md", false)?;

    assert_eq!(SURFACE_WIDTH, scaled.crop.width);
    assert_eq!(CROP_HEIGHT, scaled.crop.height);
    assert_eq!(
        KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH,
        scaled.rendered_logical_width
    );
    assert_eq!(
        KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT,
        scaled.rendered_logical_height
    );
    assert_eq!(
        KATANA_REFERENCE_CROP_PHYSICAL_WIDTH,
        scaled.crop_physical_width
    );
    assert!(
        scaled
            .crop_physical_height
            .abs_diff(KATANA_REFERENCE_CROP_PHYSICAL_HEIGHT)
            <= 1,
        "storybook score crop physical height must match the KatanA crop within rounding: expected={} actual={}",
        KATANA_REFERENCE_CROP_PHYSICAL_HEIGHT,
        scaled.crop_physical_height
    );
    assert_eq!(
        KATANA_REFERENCE_CROP_PHYSICAL_WIDTH,
        scaled.rendered_physical_width
    );
    assert!(
        scaled
            .rendered_physical_height
            .abs_diff(KATANA_REFERENCE_CROP_PHYSICAL_HEIGHT)
            <= 1,
        "storybook score rendered physical height must match the KatanA crop within rounding: expected={} actual={}",
        KATANA_REFERENCE_CROP_PHYSICAL_HEIGHT,
        scaled.rendered_physical_height
    );
    Ok(())
}

#[test]
fn storybook_sample_diagrams_score_uses_katana_preview_content_rect()
-> Result<(), Box<dyn std::error::Error>> {
    let scaled =
        PreviewCrop::render_storybook_top_score_crop_info("katana/sample_diagrams.md", true)?;

    assert_eq!(
        KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH,
        scaled.rendered_logical_width
    );
    assert_eq!(
        KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT,
        scaled.rendered_logical_height
    );
    assert_eq!(
        KATANA_REFERENCE_CROP_PHYSICAL_WIDTH,
        scaled.rendered_physical_width
    );
    assert_eq!(
        KATANA_REFERENCE_CROP_PHYSICAL_HEIGHT,
        scaled.rendered_physical_height
    );
    Ok(())
}

#[test]
fn storybook_preview_crop_score_excludes_storybook_overlay_controls()
-> Result<(), Box<dyn std::error::Error>> {
    let diagrams = PreviewCrop::render_score_scene("katana/sample_diagrams.md", true)?;
    assert_no_overlay_controls(diagrams.tree.root(), "katana/sample_diagrams.md");

    let code_blocks = PreviewCrop::render_score_scene("katana/sample_basic.md", false)?;
    assert_no_overlay_controls(code_blocks.tree.root(), "katana/sample_basic.md");
    Ok(())
}

#[test]
fn storybook_preview_crop_score_excludes_host_scrollbar() -> Result<(), Box<dyn std::error::Error>>
{
    let rendered =
        PreviewCrop::render_storybook_top_score_crop_info("katana/sample_diagrams.md", true)?;

    assert_eq!(0, right_edge_scrollbar_pixels(&rendered.crop));
    Ok(())
}

#[test]
fn storybook_sample_top_local_text_metrics_match_katana_reference()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(KATANA_PREVIEW_CROP_REFERENCE)?;
    let candidate = PreviewCrop::render_storybook_top_score_crop("katana/sample.md", false)?;
    let reference_metrics = LocalTextMetrics::collect(&reference)?;
    let candidate_metrics = LocalTextMetrics::collect(&candidate)?;

    assert!(
        within_percent(
            candidate_metrics.title_height,
            reference_metrics.title_height,
            90,
            115
        ),
        "storybook title text is crushed relative to KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    assert!(
        within_percent(
            candidate_metrics.body_first_height,
            reference_metrics.body_first_height,
            90,
            115
        ),
        "storybook first body line is crushed relative to KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    assert!(
        candidate_metrics
            .body_second_min_y
            .abs_diff(reference_metrics.body_second_min_y)
            <= 2
            && candidate_metrics
                .body_second_max_y
                .abs_diff(reference_metrics.body_second_max_y)
                <= 2,
        "storybook second wrapped body line is vertically misregistered relative to KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    assert!(
        within_percent(
            candidate_metrics.link_blue_count,
            reference_metrics.link_blue_count,
            80,
            140
        ),
        "storybook language link lost too many blue text/underline pixels relative to KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    assert!(
        within_percent(
            candidate_metrics.link_blue_width,
            reference_metrics.link_blue_width,
            90,
            110
        ),
        "storybook language link underline width diverges from KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    Ok(())
}

#[test]
fn storybook_centered_html_section_advances_match_current_katana()
-> Result<(), Box<dyn std::error::Error>> {
    use sha2::{Digest, Sha256};

    let root = workspace_root()?;
    let receipt_path =
        root.join("assets/reference/katana/preview_crops/sample-top-macos-receipt.json");
    let receipt: serde_json::Value = serde_json::from_slice(&std::fs::read(receipt_path)?)?;
    let reference = std::fs::read(root.join(KATANA_PREVIEW_CROP_MACOS_REFERENCE))?;
    assert_eq!(
        Sha256::digest(&reference)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>(),
        receipt["sha256"].as_str().ok_or("missing reference hash")?
    );
    assert_eq!(receipt["viewport"], serde_json::json!([1187, 2225]));
    let scene =
        PreviewCrop::render_score_scene_for_viewport("katana/sample.md", 1187, 2225, false)?;
    let heading_y = |prefix: &str| -> Result<f64, Box<dyn std::error::Error>> {
        scene
            .targets
            .iter()
            .find(|target| target.source.raw.text.starts_with(prefix))
            .map(|target| f64::from(target.rect.y))
            .ok_or_else(|| format!("missing heading: {prefix}").into())
    };
    for (first, second) in [
        ("1.1", "1.2"),
        ("1.3", "1.4"),
        ("1.4", "1.5"),
        ("1.5", "1.6"),
    ] {
        let first_y = heading_y(&format!("### {first} "))?;
        let second_y = heading_y(&format!("### {second} "))?;
        let reference_first = receipt["heading_anchor_y"][first]
            .as_f64()
            .ok_or("missing first reference anchor")?;
        let reference_second = receipt["heading_anchor_y"][second]
            .as_f64()
            .ok_or("missing second reference anchor")?;
        let actual_advance = second_y - first_y;
        let reference_advance = reference_second - reference_first;
        assert!(
            (actual_advance - reference_advance).abs() <= 0.5,
            "section {first} to {second}: actual advance {actual_advance}, reference {reference_advance}"
        );
    }
    Ok(())
}

#[test]
fn storybook_sample_rule_and_following_heading_bands_match_katana_reference()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(KATANA_PREVIEW_CROP_REFERENCE)?;
    let candidate = PreviewCrop::render_storybook_top_score_crop("katana/sample.md", false)?;
    let reference_metrics = LocalRuleHeadingMetrics::collect(&reference)?;
    let candidate_metrics = LocalRuleHeadingMetrics::collect(&candidate)?;

    assert!(
        candidate_metrics
            .rule
            .min_y
            .abs_diff(reference_metrics.rule.min_y)
            <= 2
            && candidate_metrics
                .rule
                .max_y
                .abs_diff(reference_metrics.rule.max_y)
                <= 2
            && within_percent(
                candidate_metrics.rule.width(),
                reference_metrics.rule.width(),
                99,
                101
            ),
        "storybook horizontal rule band diverges from KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    assert!(
        candidate_metrics
            .heading
            .min_y
            .abs_diff(reference_metrics.heading.min_y)
            <= 2
            && candidate_metrics
                .heading
                .max_y
                .abs_diff(reference_metrics.heading.max_y)
                <= 2,
        "storybook heading after horizontal rule diverges from KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    Ok(())
}

#[test]
fn storybook_sample_rule_heading_locator_handles_both_reference_wraps()
-> Result<(), Box<dyn std::error::Error>> {
    let macos =
        LocalRuleHeadingMetrics::collect(&PreviewCrop::load(KATANA_PREVIEW_CROP_MACOS_REFERENCE)?)?;
    let linux_x64 = LocalRuleHeadingMetrics::collect(&PreviewCrop::load(
        KATANA_PREVIEW_CROP_LINUX_X64_REFERENCE,
    )?)?;
    assert_eq!((205, 241), (macos.rule.max_y, macos.heading.min_y));
    assert_eq!((178, 215), (linux_x64.rule.max_y, linux_x64.heading.min_y));
    Ok(())
}

#[test]
fn storybook_sample_badge_rows_match_katana_reference_bands()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(KATANA_PREVIEW_CROP_REFERENCE)?;
    let candidate = PreviewCrop::render_storybook_top_score_crop("katana/sample.md", false)?;
    let reference_metrics = LocalBadgeMetrics::collect(&reference)?;
    let candidate_metrics = LocalBadgeMetrics::collect(&candidate)?;
    assert_eq!(2, reference_metrics.rows.len());
    assert_eq!(2, candidate_metrics.rows.len());

    for (index, (reference_row, candidate_row)) in reference_metrics
        .rows
        .iter()
        .zip(candidate_metrics.rows.iter())
        .take(2)
        .enumerate()
    {
        let min_y_tolerance = if index == 0 { 1 } else { 2 };
        assert!(
            candidate_row.min_y.abs_diff(reference_row.min_y) <= min_y_tolerance
                && candidate_row.max_y.abs_diff(reference_row.max_y) <= 1
                && within_percent(candidate_row.width(), reference_row.width(), 96, 104)
                && within_percent(candidate_row.height(), reference_row.height(), 94, 106),
            "storybook badge row {index} diverges from KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
        );
    }
    Ok(())
}

#[test]
fn storybook_sample_badge_targets_align_with_katana_reference_bands()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(KATANA_PREVIEW_CROP_REFERENCE)?;
    let reference_metrics = LocalBadgeMetrics::collect(&reference)?;
    let scene = PreviewCrop::render_score_scene_for_viewport(
        "katana/sample.md",
        KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH,
        KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT,
        false,
    )?;
    let badge_targets = sample_badge_targets(&scene);

    assert!(
        badge_targets.len() >= 2,
        "storybook sample must expose badge rows as KUC semantic targets: {badge_targets:?}"
    );
    let mut mismatches = Vec::new();
    for (index, (reference_row, target)) in reference_metrics
        .rows
        .iter()
        .zip(badge_targets.iter())
        .take(2)
        .enumerate()
    {
        let crop_scale = CROP_HEIGHT as f32 / KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT as f32;
        let center_inset = (28.0 - 20.0) / 2.0;
        let expected_top_logical = (reference_row.min_y as f32 / crop_scale - center_inset).floor();
        let expected_bottom_logical =
            ((reference_row.max_y + 1) as f32 / crop_scale + center_inset).ceil();
        let expected_top = (expected_top_logical * crop_scale).floor() as usize;
        let expected_bottom = (expected_bottom_logical * crop_scale).ceil() as usize;
        let actual_top = (target.rect.y * crop_scale).floor().max(0.0) as usize;
        let actual_bottom = ((target.rect.y + target.rect.height) * crop_scale)
            .ceil()
            .max(0.0) as usize;
        if actual_top.abs_diff(expected_top) > 2 || actual_bottom.abs_diff(expected_bottom) > 2 {
            mismatches.push(format!(
                "index={index} expected_top={expected_top} actual_top={actual_top} expected_bottom={expected_bottom} actual_bottom={actual_bottom} reference_row={reference_row:?} target={target:?}"
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "storybook badge target y-positions diverge from KatanA reference: {}",
        mismatches.join("; ")
    );
    Ok(())
}

#[test]
fn storybook_sample_diagrams_dark_top_text_metrics_match_katana_reference()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(KATANA_SAMPLE_DIAGRAMS_CROP_REFERENCE)?;
    let candidate =
        PreviewCrop::render_storybook_top_score_crop("katana/sample_diagrams.md", true)?;
    let reference_metrics = LocalTextMetrics::collect_dark(&reference)?;
    let candidate_metrics = LocalTextMetrics::collect_dark(&candidate)?;

    assert!(
        within_percent(
            candidate_metrics.title_height,
            reference_metrics.title_height,
            90,
            115
        ) && within_percent(
            candidate_metrics.title_width,
            reference_metrics.title_width,
            96,
            104
        ),
        "storybook dark sample diagrams title is crushed or too narrow relative to KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    assert!(
        candidate_metrics
            .title_to_body_gap()
            .abs_diff(reference_metrics.title_to_body_gap())
            <= 2,
        "storybook dark sample diagrams title/body spacing diverges from KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    assert!(
        within_percent(
            candidate_metrics.body_first_height,
            reference_metrics.body_first_height,
            90,
            115
        ) && within_percent(
            candidate_metrics.body_first_width,
            reference_metrics.body_first_width,
            96,
            104
        ),
        "storybook dark sample diagrams intro body is crushed or too narrow relative to KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    assert!(
        within_percent(
            candidate_metrics.link_blue_width,
            reference_metrics.link_blue_width,
            95,
            110
        ),
        "storybook dark sample diagrams language link underline width diverges from KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    Ok(())
}

#[test]
fn storybook_sample_diagrams_heading_preserves_emoji_span_contract()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = PreviewCrop::render_score_scene("katana/sample_diagrams.md", true)?;
    let heading = find_text_node(scene.tree.root(), "KatanA Rendering")
        .ok_or("sample diagrams heading text node must be present")?;

    assert!(
        heading
            .props()
            .text
            .spans
            .iter()
            .any(|span| span.text == "🧪" && span.style.emoji),
        "sample diagrams heading must preserve the leading emoji as an OS emoji span: label={:?} spans={:?}",
        heading.props().label,
        heading.props().text.spans
    );
    Ok(())
}

#[test]
fn storybook_sample_diagrams_local_svg_metrics_match_katana_reference()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(KATANA_SAMPLE_DIAGRAMS_CROP_REFERENCE)?;
    let candidate =
        PreviewCrop::render_storybook_top_score_crop("katana/sample_diagrams.md", true)?;
    let reference_metrics = LocalDiagramMetrics::collect(&reference)?;
    let candidate_metrics = LocalDiagramMetrics::collect(&candidate)?;

    assert!(
        within_percent(
            candidate_metrics.foreground_pixels,
            reference_metrics.foreground_pixels,
            85,
            115
        ),
        "storybook diagram foreground density diverges from KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    assert!(
        within_percent(
            candidate_metrics.edge_pixels,
            reference_metrics.edge_pixels,
            85,
            125
        ),
        "storybook diagram edge detail is too low relative to KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    assert!(
        within_percent(
            candidate_metrics.mid_tone_pixels,
            reference_metrics.mid_tone_pixels,
            85,
            125
        ),
        "storybook diagram anti-aliased mid-tone detail is too low relative to KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    assert!(
        within_percent(
            candidate_metrics.bbox_width,
            reference_metrics.bbox_width,
            95,
            105
        ),
        "storybook diagram width diverges from KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    assert!(
        within_percent(
            candidate_metrics.bbox_height,
            reference_metrics.bbox_height,
            95,
            105
        ),
        "storybook diagram height diverges from KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    Ok(())
}

#[test]
fn storybook_sample_diagrams_first_flowchart_bbox_matches_katana_reference()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(KATANA_SAMPLE_DIAGRAMS_CROP_REFERENCE)?;
    let candidate =
        PreviewCrop::render_storybook_top_score_crop("katana/sample_diagrams.md", true)?;
    let reference_metrics = LocalDiagramBbox::collect(&reference, 300..800, 250)?;
    let candidate_metrics = LocalDiagramBbox::collect(&candidate, 300..800, 250)?;

    assert!(
        candidate_metrics.min_x.abs_diff(reference_metrics.min_x) <= 2
            && candidate_metrics
                .center_x_twice()
                .abs_diff(reference_metrics.center_x_twice())
                <= 4
            && candidate_metrics.min_y.abs_diff(reference_metrics.min_y) <= 6
            && within_percent(candidate_metrics.width, reference_metrics.width, 96, 104)
            && within_percent(candidate_metrics.height, reference_metrics.height, 96, 104),
        "storybook first flowchart bbox diverges from KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    Ok(())
}

#[test]
fn storybook_sample_diagrams_major_diagram_bboxes_match_katana_reference()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(KATANA_SAMPLE_DIAGRAMS_CROP_REFERENCE)?;
    let candidate =
        PreviewCrop::render_storybook_top_score_crop("katana/sample_diagrams.md", true)?;
    #[cfg(not(target_os = "linux"))]
    let windows = [
        DiagramBboxWindow::new("flowchart", 300, 850, 250),
        DiagramBboxWindow::new("sequence", 900, 1_300, 250),
        DiagramBboxWindow::new("class", 1_350, 1_880, 250),
        DiagramBboxWindow::new("state", 1_900, 2_390, 250),
    ];
    #[cfg(target_os = "linux")]
    let windows = [
        DiagramBboxWindow::new("flowchart", 300, 840, 250),
        DiagramBboxWindow::new("sequence", 850, 1_270, 250),
        DiagramBboxWindow::new("class", 1_300, 1_850, 250),
        DiagramBboxWindow::new("state", 1_850, 2_345, 250),
    ];
    let mut mismatches = Vec::new();
    let mut summaries = Vec::new();

    for window in windows {
        let reference_metrics = LocalDiagramBbox::collect(
            &reference,
            window.start_y..window.end_y,
            window.min_x_limit,
        )?;
        let candidate_metrics = LocalDiagramBbox::collect(
            &candidate,
            window.start_y..window.end_y,
            window.min_x_limit,
        )?;
        summaries.push(format!(
            "{} reference={reference_metrics:?} candidate={candidate_metrics:?}",
            window.label
        ));
        if candidate_metrics.min_x.abs_diff(reference_metrics.min_x) > 2
            || candidate_metrics
                .center_x_twice()
                .abs_diff(reference_metrics.center_x_twice())
                > 4
            || candidate_metrics.min_y.abs_diff(reference_metrics.min_y) > 6
            || !within_percent(candidate_metrics.width, reference_metrics.width, 96, 104)
            || !within_percent(candidate_metrics.height, reference_metrics.height, 96, 104)
        {
            mismatches.push(format!(
                "{} reference={reference_metrics:?} candidate={candidate_metrics:?}",
                window.label
            ));
        }
    }

    assert!(
        mismatches.is_empty(),
        "storybook major diagram bboxes diverge from KatanA reference: mismatches={}; all={}",
        mismatches.join("; "),
        summaries.join("; ")
    );
    Ok(())
}

#[test]
fn diagram_bbox_detects_dark_fill_and_position_changes() -> Result<(), Box<dyn std::error::Error>> {
    let make_crop = |left: usize, right: usize, top: usize| {
        let mut rgba = vec![30; 80 * 50 * 4];
        for pixel in rgba.as_chunks_mut::<4>().0 {
            pixel[3] = 255;
        }
        for y in top..top + 20 {
            for x in left..right {
                let offset = (y * 80 + x) * 4;
                rgba[offset..offset + 3].fill(45);
            }
        }
        PreviewCrop {
            width: 80,
            height: 50,
            rgba,
        }
    };
    let reference = LocalDiagramBbox::collect(&make_crop(20, 60, 10), 0..50, 0)?;
    let shifted = LocalDiagramBbox::collect(&make_crop(24, 64, 10), 0..50, 0)?;
    let shifted_down = LocalDiagramBbox::collect(&make_crop(20, 60, 17), 0..50, 0)?;
    let clipped = LocalDiagramBbox::collect(&make_crop(20, 50, 10), 0..50, 0)?;
    assert_eq!((reference.min_x, reference.width), (20, 40));
    assert!(shifted.min_x.abs_diff(reference.min_x) > 2);
    assert!(shifted_down.min_y.abs_diff(reference.min_y) > 6);
    assert!(!within_percent(clipped.width, reference.width, 96, 104));
    Ok(())
}

#[test]
fn gantt_reference_window_rejects_a_missing_chart() -> Result<(), Box<dyn std::error::Error>> {
    let mut crop = PreviewCrop::load(KATANA_SAMPLE_DIAGRAMS_TALL_REFERENCE)?;
    let reference = LocalDiagramBbox::collect_with_min_row_pixels(&crop, GANTT_WINDOW, 250, 100)?;
    assert!(reference.max_y >= GANTT_BOTTOM_ROWS.start);
    for y in GANTT_WINDOW {
        for x in 250..crop.width {
            let offset = (y * crop.width + x) * 4;
            crop.rgba[offset..offset + 3].fill(0);
        }
    }
    assert!(LocalDiagramBbox::collect_with_min_row_pixels(&crop, GANTT_WINDOW, 250, 100).is_err());
    Ok(())
}

#[test]
fn storybook_sample_diagrams_gantt_tail_matches_katana_reference_crop()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(KATANA_SAMPLE_DIAGRAMS_TALL_REFERENCE)?;
    let candidate = PreviewCrop::render_storybook_tall_diagram_crop()?;
    let reference_metrics =
        LocalDiagramBbox::collect_with_min_row_pixels(&reference, GANTT_WINDOW, 250, 100)?;
    let candidate_metrics =
        LocalDiagramBbox::collect_with_min_row_pixels(&candidate, GANTT_WINDOW, 250, 100)?;

    assert!(
        candidate_metrics.max_y + 6 >= reference_metrics.max_y
            && within_percent(candidate_metrics.height, reference_metrics.height, 96, 104),
        "storybook Gantt body tail is clipped relative to KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    Ok(())
}

#[test]
fn storybook_sample_diagrams_gantt_tail_bottom_block_matches_katana_reference()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(KATANA_SAMPLE_DIAGRAMS_TALL_REFERENCE)?;
    let candidate = PreviewCrop::render_storybook_tall_diagram_crop()?;
    let reference_rows = bright_row_counts(&reference, GANTT_BOTTOM_ROWS, 250);
    let candidate_rows = bright_row_counts(&candidate, GANTT_BOTTOM_ROWS, 250);
    let mut mismatches = Vec::new();

    for (row, (reference_count, candidate_count)) in
        reference_rows.iter().zip(candidate_rows.iter()).enumerate()
    {
        if *reference_count >= 300 && *candidate_count * 100 < *reference_count * 80 {
            mismatches.push((row, *reference_count, *candidate_count));
        }
    }
    let max_run = max_consecutive_rows(mismatches.iter().map(|(row, _, _)| *row));

    assert!(
        max_run < 3,
        "storybook Gantt bottom tail rows disappear relative to KatanA reference: mismatches={:?}; max_run={max_run}; reference={reference_rows:?}; candidate={candidate_rows:?}; reference_profile={:?}; candidate_profile={:?}",
        mismatches,
        bright_row_profile(&reference, GANTT_WINDOW, 250),
        bright_row_profile(&candidate, GANTT_WINDOW, 250),
    );
    Ok(())
}

#[test]
fn storybook_sample_diagrams_score_scene_uses_retina_image_surfaces()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = PreviewCrop::render_score_scene("katana/sample_diagrams.md", true)?;
    let plans = UiImageSurfaceRenderPlan::collect_from_tree(&scene.tree);

    assert!(plans.len() >= 5, "diagram image surfaces missing");
    assert!(
        plans.iter().all(|plan| plan.content_scale >= 100),
        "diagram surfaces must keep explicit content scale: {plans:?}"
    );
    for (index, plan) in plans.iter().enumerate() {
        eprintln!(
            "score-image-surface[{index}] physical={}x{} scale={} logical={}x{} node={}x{}",
            plan.width,
            plan.height,
            plan.content_scale,
            logical_extent(plan.width, plan.content_scale),
            logical_extent(plan.height, plan.content_scale),
            dimension_label(
                &collect_image_surface_nodes(scene.tree.root())[index]
                    .props()
                    .common
                    .width
            ),
            dimension_label(
                &collect_image_surface_nodes(scene.tree.root())[index]
                    .props()
                    .common
                    .height
            )
        );
    }
    for (index, node) in collect_image_surface_nodes(scene.tree.root())
        .iter()
        .take(5)
        .enumerate()
    {
        eprintln!(
            "score-image-foreground[{index}] {:?}",
            image_surface_foreground_bbox(node)
        );
    }
    for (index, target) in scene
        .targets
        .iter()
        .filter(|target| target.artifact_id.0.contains(":Svg"))
        .take(16)
        .enumerate()
    {
        eprintln!(
            "score-image-target[{index}] y={} h={} id={}",
            target.rect.y, target.rect.height, target.node_id.0
        );
    }
    Ok(())
}

struct PreviewCrop {
    width: usize,
    height: usize,
    rgba: Vec<u8>,
}

struct PreviewCropRender {
    crop: PreviewCrop,
    rendered_logical_width: usize,
    rendered_logical_height: usize,
    rendered_physical_width: usize,
    rendered_physical_height: usize,
    crop_physical_width: usize,
    crop_physical_height: usize,
}

#[derive(Debug)]
struct LocalTextMetrics {
    title_width: usize,
    title_height: usize,
    title_min_y: usize,
    body_first_width: usize,
    body_first_height: usize,
    body_first_min_y: usize,
    body_second_min_y: usize,
    body_second_max_y: usize,
    link_blue_count: usize,
    link_blue_width: usize,
}

impl LocalTextMetrics {
    fn title_to_body_gap(&self) -> usize {
        self.body_first_min_y.saturating_sub(self.title_min_y)
    }
}

#[derive(Debug)]
struct LocalBadgeMetrics {
    rows: Vec<ContentBand>,
}

#[derive(Debug)]
struct LocalRuleHeadingMetrics {
    rule: ContentBand,
    heading: ContentBand,
}

fn within_percent(
    candidate: usize,
    reference: usize,
    min_percent: usize,
    max_percent: usize,
) -> bool {
    let lower = reference.saturating_mul(min_percent) / 100;
    let upper = reference.saturating_mul(max_percent).div_ceil(100);
    candidate >= lower && candidate <= upper
}

impl LocalBadgeMetrics {
    fn collect(crop: &PreviewCrop) -> Result<Self, Box<dyn std::error::Error>> {
        // WHY: 塗りつぶされた badge と、同じ幅の見出し文字を区別する。
        let rows = content_bands_by(crop, is_badge_foreground_pixel)
            .into_iter()
            .filter(|band| {
                band.min_y >= 700
                    && band.max_y <= 1_450
                    && band.height() >= 18
                    && band.width() >= band.height()
                    && band.width() <= 360
                    && band.min_x >= 400
                    && band.max_x <= 860
                    && band.pixels * 4 >= band.width() * band.height() * 3
            })
            .collect::<Vec<_>>();
        if rows.len() < 2 {
            return Err(format!("expected at least two badge rows: {rows:?}").into());
        }
        Ok(Self { rows })
    }
}

impl LocalRuleHeadingMetrics {
    fn collect(crop: &PreviewCrop) -> Result<Self, Box<dyn std::error::Error>> {
        let rule = wide_horizontal_band(crop, 170..220, crop.width * 3 / 4)
            .ok_or("expected top horizontal rule band")?;
        // WHY: 折り返し行数がOSで異なるため、絶対座標ではなく区切り線の直後を探す。
        // 位置の合否は、参照との既存の絶対座標比較で別途判定する。
        let heading = content_bands(crop)
            .into_iter()
            .find(|band| band.min_y > rule.max_y)
            .filter(|band| {
                band.min_y - rule.max_y <= 95 && band.width() >= 600 && band.height() >= 12
            })
            .ok_or("expected heading after top horizontal rule")?;
        Ok(Self { rule, heading })
    }
}

fn sample_badge_targets(
    scene: &crate::preview::PreviewScene,
) -> Vec<&katana_document_viewer::ViewerTarget> {
    scene
        .targets
        .iter()
        .filter(|target| target.source.raw.text.contains("img.shields.io/badge"))
        .collect()
}

impl LocalTextMetrics {
    fn collect(crop: &PreviewCrop) -> Result<Self, Box<dyn std::error::Error>> {
        let bands = content_bands(crop);
        Self::from_bands(crop, bands)
    }

    fn collect_dark(crop: &PreviewCrop) -> Result<Self, Box<dyn std::error::Error>> {
        let bands = dark_content_bands(crop);
        Self::from_bands(crop, bands)
    }

    fn from_bands(
        crop: &PreviewCrop,
        bands: Vec<ContentBand>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let [title, body_first, body_second, ..] = bands.as_slice() else {
            return Err(format!("expected title and wrapped body bands: {bands:?}").into());
        };
        if !(title.max_y < body_first.min_y && body_first.max_y < body_second.min_y) {
            return Err(format!(
                "expected title and wrapped body bands in vertical order: {bands:?}"
            )
            .into());
        }
        let link_blue = link_blue_bounds(crop)
            .ok_or_else(|| format!("expected language link blue pixels: {bands:?}"))?;
        Ok(Self {
            title_width: title.width(),
            title_height: title.height(),
            title_min_y: title.min_y,
            body_first_width: body_first.width(),
            body_first_height: body_first.height(),
            body_first_min_y: body_first.min_y,
            body_second_min_y: body_second.min_y,
            body_second_max_y: body_second.max_y,
            link_blue_count: link_blue.count,
            link_blue_width: link_blue.width(),
        })
    }
}

#[derive(Clone, Copy, Debug)]
struct ContentBand {
    min_x: usize,
    max_x: usize,
    min_y: usize,
    max_y: usize,
    pixels: usize,
}

impl ContentBand {
    fn new(y: usize) -> Self {
        Self {
            min_x: usize::MAX,
            max_x: 0,
            min_y: y,
            max_y: y,
            pixels: 0,
        }
    }

    fn observe(&mut self, x: usize) {
        self.min_x = self.min_x.min(x);
        self.max_x = self.max_x.max(x);
        self.pixels += 1;
    }

    fn valid(self) -> Option<Self> {
        (self.pixels >= 4 && self.pixels <= 900).then_some(self)
    }

    fn merge(&mut self, other: Self) {
        self.min_x = self.min_x.min(other.min_x);
        self.max_x = self.max_x.max(other.max_x);
        self.min_y = self.min_y.min(other.min_y);
        self.max_y = self.max_y.max(other.max_y);
        self.pixels += other.pixels;
    }

    fn height(self) -> usize {
        self.max_y - self.min_y + 1
    }

    fn width(self) -> usize {
        self.max_x - self.min_x + 1
    }
}

fn wide_horizontal_band(
    crop: &PreviewCrop,
    y_range: std::ops::Range<usize>,
    min_pixels: usize,
) -> Option<ContentBand> {
    let mut current: Option<ContentBand> = None;
    let mut bands = Vec::new();
    for y in y_range {
        let mut row = ContentBand::new(y);
        for x in 0..crop.width {
            if is_non_background_pixel(crop, x, y) {
                row.observe(x);
            }
        }
        if row.pixels < min_pixels {
            if let Some(band) = current.take() {
                bands.push(band);
            }
            continue;
        }
        match &mut current {
            Some(band) if row.min_y <= band.max_y + 1 => band.merge(row),
            Some(_) => {
                if let Some(band) = current.replace(row) {
                    bands.push(band);
                }
            }
            None => current = Some(row),
        }
    }
    if let Some(band) = current {
        bands.push(band);
    }
    bands.into_iter().max_by_key(|band| band.pixels)
}

#[derive(Clone, Copy, Debug)]
struct BlueBounds {
    min_x: usize,
    max_x: usize,
    count: usize,
}

impl BlueBounds {
    fn width(self) -> usize {
        self.max_x - self.min_x + 1
    }
}

#[derive(Debug)]
struct LocalDiagramMetrics {
    foreground_pixels: usize,
    edge_pixels: usize,
    mid_tone_pixels: usize,
    bbox_width: usize,
    bbox_height: usize,
}

#[derive(Debug)]
struct LocalDiagramBbox {
    min_x: usize,
    max_x: usize,
    min_y: usize,
    max_y: usize,
    width: usize,
    height: usize,
}

#[derive(Clone, Copy)]
struct DiagramBboxWindow {
    label: &'static str,
    start_y: usize,
    end_y: usize,
    min_x_limit: usize,
}

impl DiagramBboxWindow {
    const fn new(label: &'static str, start_y: usize, end_y: usize, min_x_limit: usize) -> Self {
        Self {
            label,
            start_y,
            end_y,
            min_x_limit,
        }
    }
}

impl LocalDiagramBbox {
    fn collect(
        crop: &PreviewCrop,
        y_range: std::ops::Range<usize>,
        min_x_limit: usize,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Self::collect_impl(crop, y_range, min_x_limit, 1)
    }

    fn collect_with_min_row_pixels(
        crop: &PreviewCrop,
        y_range: std::ops::Range<usize>,
        min_x_limit: usize,
        min_row_pixels: usize,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Self::collect_impl(crop, y_range, min_x_limit, min_row_pixels)
    }

    fn collect_impl(
        crop: &PreviewCrop,
        y_range: std::ops::Range<usize>,
        min_x_limit: usize,
        min_row_pixels: usize,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let mut min_x = usize::MAX;
        let mut min_y = usize::MAX;
        let mut max_x = 0usize;
        let mut max_y = 0usize;
        let mut pixels = 0usize;
        for y in y_range {
            let mut row_pixels = 0usize;
            let mut row_min_x = usize::MAX;
            let mut row_max_x = 0usize;
            for x in min_x_limit..crop.width {
                // WHY: 暗色の図形塗りは輝度45前後で、背景30から分離できる。
                if crop.brightness(x, y) <= 40 {
                    continue;
                }
                row_pixels += 1;
                row_min_x = row_min_x.min(x);
                row_max_x = row_max_x.max(x);
            }
            if row_pixels < min_row_pixels {
                continue;
            }
            pixels += row_pixels;
            min_x = min_x.min(row_min_x);
            min_y = min_y.min(y);
            max_x = max_x.max(row_max_x);
            max_y = max_y.max(y);
        }
        if pixels == 0 {
            return Err("expected diagram pixels in bbox window".into());
        }
        Ok(Self {
            min_x,
            max_x,
            min_y,
            max_y,
            width: max_x - min_x + 1,
            height: max_y - min_y + 1,
        })
    }

    fn center_x_twice(&self) -> usize {
        self.min_x + self.max_x
    }
}

impl LocalDiagramMetrics {
    fn collect(crop: &PreviewCrop) -> Result<Self, Box<dyn std::error::Error>> {
        let scan_top = crop.height / 3;
        let mut foreground_pixels = 0usize;
        let mut edge_pixels = 0usize;
        let mut mid_tone_pixels = 0usize;
        let mut min_x = usize::MAX;
        let mut min_y = usize::MAX;
        let mut max_x = 0usize;
        let mut max_y = 0usize;

        for y in scan_top..crop.height {
            for x in 0..crop.width {
                let brightness = crop.brightness(x, y);
                if brightness <= 70 {
                    continue;
                }
                foreground_pixels += 1;
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
                if (85..=190).contains(&brightness) {
                    mid_tone_pixels += 1;
                }
                let horizontal_edge =
                    x + 1 < crop.width && brightness.abs_diff(crop.brightness(x + 1, y)) >= 24;
                let vertical_edge =
                    y + 1 < crop.height && brightness.abs_diff(crop.brightness(x, y + 1)) >= 24;
                if horizontal_edge || vertical_edge {
                    edge_pixels += 1;
                }
            }
        }

        if foreground_pixels == 0 {
            return Err("expected diagram foreground pixels in sample diagrams crop".into());
        }
        Ok(Self {
            foreground_pixels,
            edge_pixels,
            mid_tone_pixels,
            bbox_width: max_x - min_x + 1,
            bbox_height: max_y - min_y + 1,
        })
    }
}

impl PreviewCrop {
    fn render_storybook_tall_diagram_crop() -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self::render_storybook_top_with_canvas_scales(
            "katana/sample_diagrams.md",
            (KATANA_REFERENCE_DEVICE_SCALE, KATANA_REFERENCE_DEVICE_SCALE),
            (KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH, 2_680),
            (SURFACE_WIDTH, 2_890),
            true,
        )?
        .crop)
    }

    fn load(relative_path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let image = image::open(workspace_root()?.join(relative_path))?.to_rgba8();
        Ok(Self {
            width: image.width() as usize,
            height: image.height() as usize,
            rgba: image.into_raw(),
        })
    }

    fn render_storybook_top_score_crop(
        path: &str,
        dark: bool,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self::render_storybook_top_score_crop_info(path, dark)?.crop)
    }

    fn render_storybook_top_score_crop_info(
        path: &str,
        dark: bool,
    ) -> Result<PreviewCropRender, Box<dyn std::error::Error>> {
        let capture = ScoreCapture::for_fixture(path);
        Self::render_storybook_top_with_canvas_scales(
            path,
            (capture.layout_scale, capture.raster_scale),
            (capture.logical_width, capture.logical_height),
            (SURFACE_WIDTH, CROP_HEIGHT),
            dark,
        )
    }

    fn render_storybook_top_with_canvas_scales(
        path: &str,
        canvas_scales: (f32, f32),
        render_size: (usize, usize),
        crop_size: (usize, usize),
        dark: bool,
    ) -> Result<PreviewCropRender, Box<dyn std::error::Error>> {
        let (layout_scale, raster_scale) = canvas_scales;
        let (render_width, render_height) = render_size;
        let (crop_width, crop_height) = crop_size;
        let scene = Self::render_score_scene_for_viewport(path, render_width, render_height, dark)?;
        let background = StorybookPalette::new(dark).preview_background();
        let mut canvas = Canvas::new_scaled_with_raster_scale(
            render_width,
            render_height,
            layout_scale,
            raster_scale,
            background,
        )
        .with_reference_capture_image_surface_extents();
        KucThemeBridge::document_host_with_typography(
            scene.theme.clone(),
            scene.document_typography,
        )
        .render(
            &mut canvas,
            scene.tree.root(),
            SurfaceArea {
                x: 0,
                y: 0,
                width: render_width,
                height: render_height,
                scroll_y: 0.0,
            },
        );
        let physical_width = canvas.width();
        let physical_height = canvas.height();
        let rgba = canvas_to_logical_rgba(&canvas, crop_width, crop_height);
        let crop = Self {
            width: crop_width,
            height: crop_height,
            rgba,
        };
        Ok(PreviewCropRender {
            crop,
            rendered_logical_width: render_width,
            rendered_logical_height: render_height,
            rendered_physical_width: physical_width,
            rendered_physical_height: physical_height,
            crop_physical_width: physical_width,
            crop_physical_height: physical_height,
        })
    }

    fn render_score_scene(
        path: &str,
        dark: bool,
    ) -> Result<crate::preview::PreviewScene, Box<dyn std::error::Error>> {
        Self::render_score_scene_for_viewport(path, SURFACE_WIDTH, CROP_HEIGHT, dark)
    }

    fn render_score_scene_for_viewport(
        path: &str,
        width: usize,
        height: usize,
        dark: bool,
    ) -> Result<crate::preview::PreviewScene, Box<dyn std::error::Error>> {
        let fixture = StorybookFixture {
            label: path.to_string(),
            path: workspace_root()?.join(format!("assets/fixtures/{path}")),
        };
        PreviewBuilder::default().build_with_typography_and_interaction(
            &fixture,
            ViewerViewport {
                width: width as f32,
                height: height as f32,
            },
            dark,
            ViewerTypographyConfig {
                preview_font_size: PREVIEW_FONT_SIZE,
            },
            score_visual_interaction(),
        )
    }

    fn pixel(&self, x: usize, y: usize) -> [u8; 4] {
        let index = (y * self.width + x) * 4;
        [
            self.rgba[index],
            self.rgba[index + 1],
            self.rgba[index + 2],
            self.rgba[index + 3],
        ]
    }

    fn brightness(&self, x: usize, y: usize) -> u8 {
        let [red, green, blue, _alpha] = self.pixel(x, y);
        ((u16::from(red) + u16::from(green) + u16::from(blue)) / 3) as u8
    }
}

#[derive(Clone, Copy)]
struct ScoreCapture {
    logical_width: usize,
    logical_height: usize,
    layout_scale: f32,
    raster_scale: f32,
}

impl ScoreCapture {
    fn for_fixture(path: &str) -> Self {
        if matches!(path, "katana/sample.md" | "katana/sample_diagrams.md") {
            return Self {
                logical_width: KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH,
                logical_height: KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT,
                layout_scale: KATANA_REFERENCE_DEVICE_SCALE,
                raster_scale: KATANA_REFERENCE_DEVICE_SCALE,
            };
        }
        Self {
            logical_width: SURFACE_WIDTH,
            logical_height: CROP_HEIGHT,
            layout_scale: LEGACY_SCORE_RENDER_SCALE,
            raster_scale: KATANA_REFERENCE_DEVICE_SCALE,
        }
    }
}

fn score_visual_interaction() -> ViewerInteractionConfig {
    ViewerInteractionConfig {
        hover_highlight_enabled: false,
        selection_enabled: false,
        image_controls_enabled: false,
        diagram_controls_enabled: false,
        code_controls_enabled: false,
    }
}

fn bright_row_counts(
    crop: &PreviewCrop,
    y_range: std::ops::Range<usize>,
    min_x_limit: usize,
) -> Vec<usize> {
    y_range
        .map(|y| {
            (min_x_limit..crop.width)
                .filter(|x| crop.brightness(*x, y) > 54)
                .count()
        })
        .collect()
}

fn max_consecutive_rows(rows: impl IntoIterator<Item = usize>) -> usize {
    let mut previous = None;
    let mut current = 0usize;
    let mut max_run = 0usize;
    for row in rows {
        if previous.is_some_and(|previous| row == previous + 1) {
            current += 1;
        } else {
            current = 1;
        }
        previous = Some(row);
        max_run = max_run.max(current);
    }
    max_run
}

fn bright_row_profile(
    crop: &PreviewCrop,
    y_range: std::ops::Range<usize>,
    min_x_limit: usize,
) -> Vec<(usize, usize)> {
    y_range
        .step_by(8)
        .map(|y| {
            let count = (min_x_limit..crop.width)
                .filter(|x| crop.brightness(*x, y) > 54)
                .count();
            (y, count)
        })
        .collect()
}

fn assert_preview_crop_score(
    reference_path: &str,
    fixture: &str,
    dump_name: &str,
    dark: bool,
    threshold: u8,
) -> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(reference_path)?;
    let candidate = PreviewCrop::render_storybook_top_score_crop(fixture, dark)?;
    let report = SurfaceParityScorer::report_with_dimensions(
        &reference.rgba,
        &candidate.rgba,
        reference.width,
        reference.height,
        candidate.width,
        candidate.height,
    );
    dump_pair(dump_name, &reference, &candidate)?;
    println!(
        "storybook_preview_crop_score fixture={fixture} threshold={threshold} report={report:?}"
    );
    assert!(
        report.score >= threshold,
        "storybook preview crop visual_score is {}/{} for {}; average={} content={} row={} r2c={} c2r={} loss_bands={:?} dimension={} reference={}x{} candidate={}x{}",
        report.score,
        threshold,
        fixture,
        report.average_score,
        report.content_score,
        report.row_score,
        report.reference_to_candidate_row_score,
        report.candidate_to_reference_row_score,
        report.reference_row_loss_bands,
        report.dimension_score,
        reference.width,
        reference.height,
        candidate.width,
        candidate.height
    );
    Ok(())
}

fn dump_pair(name: &str, reference: &PreviewCrop, candidate: &PreviewCrop) -> std::io::Result<()> {
    let Ok(directory) = std::env::var("KDV_STORYBOOK_PREVIEW_CROP_DUMP_DIR") else {
        return Ok(());
    };
    SurfaceDump::write_pair(
        Path::new(&directory),
        name,
        SurfaceDumpImage::new(&reference.rgba, reference.width, reference.height),
        SurfaceDumpImage::new(&candidate.rgba, candidate.width, candidate.height),
    )
}

fn workspace_root() -> Result<PathBuf, std::io::Error> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .ok_or_else(|| std::io::Error::other("storybook crate must be under workspace tools"))
}

fn action_count(node: &UiNode, action: &str) -> usize {
    usize::from(node.props().interaction.value == action)
        + node
            .children()
            .iter()
            .map(|child| action_count(child, action))
            .sum::<usize>()
}

fn assert_no_overlay_controls(node: &UiNode, fixture: &str) {
    assert_eq!(
        0,
        action_count(node, "copy-code"),
        "score crop must exclude code copy controls for {fixture}"
    );
    assert_eq!(
        0,
        action_count(node, "copy-source"),
        "score crop must exclude diagram copy controls for {fixture}"
    );
    assert_eq!(
        0,
        action_count(node, "fullscreen"),
        "score crop must exclude diagram fullscreen controls for {fixture}"
    );
    assert_eq!(
        0,
        action_count(node, "zoom-in"),
        "score crop must exclude diagram zoom controls for {fixture}"
    );
    assert_eq!(
        0,
        action_count(node, "reset-view"),
        "score crop must exclude diagram reset controls for {fixture}"
    );
    let mut host_actions = Vec::new();
    collect_host_actions(node, &mut host_actions);
    assert!(
        host_actions
            .iter()
            .all(|action| !action.starts_with("diagram:") && !action.starts_with("code:")),
        "score crop must not include media overlay host actions for {fixture}: {host_actions:?}"
    );
}

fn collect_host_actions(node: &UiNode, actions: &mut Vec<String>) {
    actions.extend(
        node.props()
            .common
            .host_actions
            .iter()
            .map(|action| action.action_id.clone()),
    );
    for child in node.children() {
        collect_host_actions(child, actions);
    }
}

fn collect_image_surface_nodes(node: &UiNode) -> Vec<&UiNode> {
    let mut nodes = Vec::new();
    collect_image_surface_nodes_into(node, &mut nodes);
    nodes
}

fn find_text_node<'a>(node: &'a UiNode, label_fragment: &str) -> Option<&'a UiNode> {
    if node.props().label.contains(label_fragment)
        && node.kind() == katana_ui_core::render_model::UiNodeKind::Text
    {
        return Some(node);
    }
    node.children()
        .iter()
        .find_map(|child| find_text_node(child, label_fragment))
}

fn collect_image_surface_nodes_into<'a>(node: &'a UiNode, nodes: &mut Vec<&'a UiNode>) {
    if node.kind() == katana_ui_core::render_model::UiNodeKind::ImageSurface {
        nodes.push(node);
    }
    for child in node.children() {
        collect_image_surface_nodes_into(child, nodes);
    }
}

fn dimension_label(value: &katana_ui_core::render_model::UiDimension) -> String {
    match value {
        katana_ui_core::render_model::UiDimension::Px(value) => value.to_string(),
        katana_ui_core::render_model::UiDimension::Auto => "auto".to_string(),
        katana_ui_core::render_model::UiDimension::Percent(value) => format!("{value}%"),
        katana_ui_core::render_model::UiDimension::Fill => "fill".to_string(),
        katana_ui_core::render_model::UiDimension::FitContent => "fit-content".to_string(),
        katana_ui_core::render_model::UiDimension::Token(value) => value.clone(),
    }
}

fn image_surface_foreground_bbox(node: &UiNode) -> Option<(u32, u32, u32, u32, usize)> {
    let image = &node.props().image_surface;
    let mut left = image.width;
    let mut top = image.height;
    let mut right = 0;
    let mut bottom = 0;
    let mut count = 0;
    for y in 0..image.height {
        for x in 0..image.width {
            let index = ((y * image.width + x) * 4) as usize;
            let red = image.rgba[index];
            let green = image.rgba[index + 1];
            let blue = image.rgba[index + 2];
            let alpha = image.rgba[index + 3];
            if alpha > 16 && u16::from(red) + u16::from(green) + u16::from(blue) > 130 {
                left = left.min(x);
                top = top.min(y);
                right = right.max(x);
                bottom = bottom.max(y);
                count += 1;
            }
        }
    }
    (count > 0).then_some((left, top, right, bottom, count))
}

fn canvas_to_logical_rgba(canvas: &Canvas, width: usize, height: usize) -> Vec<u8> {
    let mut rgba = Vec::with_capacity(canvas.width() * canvas.height() * 4);
    for color in canvas.pixels() {
        rgba.push(((color >> 16) & 0xff) as u8);
        rgba.push(((color >> 8) & 0xff) as u8);
        rgba.push((color & 0xff) as u8);
        rgba.push(0xff);
    }
    let Some(image) =
        image::RgbaImage::from_raw(canvas.width() as u32, canvas.height() as u32, rgba)
    else {
        return vec![0xff; width * height * 4];
    };
    box_resize_rgba(&image, width as u32, height as u32)
}

fn box_resize_rgba(image: &image::RgbaImage, width: u32, height: u32) -> Vec<u8> {
    // WHY: KatanA canonical crop と同じ Box 縮小を、外部ツールなしで全OSに再現する。
    let source_width = u64::from(image.width());
    let source_height = u64::from(image.height());
    let target_width = u64::from(width);
    let target_height = u64::from(height);
    let target_pixel_weight = source_width * source_height;
    let mut output = Vec::with_capacity(width as usize * height as usize * 4);

    for target_y in 0..target_height {
        let target_top = target_y * source_height;
        let target_bottom = (target_y + 1) * source_height;
        let source_y_start = target_top / target_height;
        let source_y_end = target_bottom.div_ceil(target_height);

        for target_x in 0..target_width {
            let target_left = target_x * source_width;
            let target_right = (target_x + 1) * source_width;
            let source_x_start = target_left / target_width;
            let source_x_end = target_right.div_ceil(target_width);
            let mut channels = [0_u64; 4];

            for source_y in source_y_start..source_y_end {
                let source_top = source_y * target_height;
                let source_bottom = (source_y + 1) * target_height;
                let vertical_weight = source_bottom.min(target_bottom) - source_top.max(target_top);
                for source_x in source_x_start..source_x_end {
                    let source_left = source_x * target_width;
                    let source_right = (source_x + 1) * target_width;
                    let horizontal_weight =
                        source_right.min(target_right) - source_left.max(target_left);
                    let weight = horizontal_weight * vertical_weight;
                    let pixel = image.get_pixel(source_x as u32, source_y as u32);
                    for (sum, channel) in channels.iter_mut().zip(pixel.0) {
                        *sum += u64::from(channel) * weight;
                    }
                }
            }

            output.extend(
                channels.map(|sum| ((sum + target_pixel_weight / 2) / target_pixel_weight) as u8),
            );
        }
    }
    output
}

fn content_bands(crop: &PreviewCrop) -> Vec<ContentBand> {
    content_bands_by(crop, is_text_like_pixel)
}

fn dark_content_bands(crop: &PreviewCrop) -> Vec<ContentBand> {
    content_bands_by(crop, is_dark_foreground_pixel)
}

fn content_bands_by(
    crop: &PreviewCrop,
    pixel_filter: fn(&PreviewCrop, usize, usize) -> bool,
) -> Vec<ContentBand> {
    let mut bands = Vec::new();
    let mut current: Option<ContentBand> = None;
    for y in 0..crop.height {
        let mut row = ContentBand::new(y);
        for x in 0..crop.width {
            if pixel_filter(crop, x, y) {
                row.observe(x);
            }
        }
        let Some(row) = row.valid() else {
            continue;
        };
        match &mut current {
            Some(band) if row.min_y <= band.max_y + 2 => band.merge(row),
            Some(_) => {
                if let Some(band) = current.replace(row) {
                    bands.push(band);
                }
            }
            None => current = Some(row),
        }
    }
    if let Some(band) = current {
        bands.push(band);
    }
    bands
}

#[test]
fn content_bands_join_disconnected_glyph_parts_but_keep_separate_lines() {
    const WIDTH: usize = 4;
    const HEIGHT: usize = 8;
    const RGBA_CHANNELS: usize = 4;
    let mut crop = PreviewCrop {
        width: WIDTH,
        height: HEIGHT,
        rgba: vec![255; WIDTH * HEIGHT * RGBA_CHANNELS],
    };
    for y in [0, 2, 5] {
        for x in 0..WIDTH {
            let offset = (y * WIDTH + x) * RGBA_CHANNELS;
            crop.rgba[offset..offset + 3].fill(0);
        }
    }

    let bands = content_bands(&crop);
    assert_eq!(2, bands.len());
    assert_eq!((0, 2, 8), (bands[0].min_y, bands[0].max_y, bands[0].pixels));
    assert_eq!((5, 5, 4), (bands[1].min_y, bands[1].max_y, bands[1].pixels));
}

fn link_blue_bounds(crop: &PreviewCrop) -> Option<BlueBounds> {
    let mut bounds: Option<BlueBounds> = None;
    let mut count = 0usize;
    for y in 0..(crop.height / 3) {
        for x in 0..crop.width {
            if !is_link_blue_pixel(crop, x, y) {
                continue;
            }
            count += 1;
            bounds = Some(match bounds {
                Some(current) => BlueBounds {
                    min_x: current.min_x.min(x),
                    max_x: current.max_x.max(x),
                    count,
                },
                None => BlueBounds {
                    min_x: x,
                    max_x: x,
                    count,
                },
            });
        }
    }
    bounds
}

fn is_text_like_pixel(crop: &PreviewCrop, x: usize, y: usize) -> bool {
    let [red, green, blue, _alpha] = crop.pixel(x, y);
    let min_channel = red.min(green).min(blue);
    let max_channel = red.max(green).max(blue);
    min_channel < 235 && !(max_channel - min_channel <= 4 && min_channel > 210)
}

fn is_badge_foreground_pixel(crop: &PreviewCrop, x: usize, y: usize) -> bool {
    let [red, green, blue, _alpha] = crop.pixel(x, y);
    let distance_from_white =
        255usize - red as usize + 255usize - green as usize + 255usize - blue as usize;
    distance_from_white > 24
}

fn is_non_background_pixel(crop: &PreviewCrop, x: usize, y: usize) -> bool {
    let [red, green, blue, _alpha] = crop.pixel(x, y);
    let distance_from_white =
        255usize - red as usize + 255usize - green as usize + 255usize - blue as usize;
    distance_from_white > 18
}

fn is_link_blue_pixel(crop: &PreviewCrop, x: usize, y: usize) -> bool {
    let [red, green, blue, _alpha] = crop.pixel(x, y);
    let red = red as i16;
    let green = green as i16;
    let blue = blue as i16;
    blue > 90 && blue > red + 20 && blue > green + 5
}

fn is_dark_foreground_pixel(crop: &PreviewCrop, x: usize, y: usize) -> bool {
    crop.brightness(x, y) > 54
}

fn right_edge_scrollbar_pixels(crop: &PreviewCrop) -> usize {
    let left = crop.width.saturating_sub(16);
    let mut count = 0;
    for y in 0..crop.height {
        for x in left..crop.width {
            let index = (y * crop.width + x) * 4;
            if crop.rgba[index] == 142 && crop.rgba[index + 1] == 142 && crop.rgba[index + 2] == 142
            {
                count += 1;
            }
        }
    }
    count
}

fn logical_extent(physical_extent: u32, content_scale: u32) -> u32 {
    let scale = u64::from(content_scale.max(1));
    ((u64::from(physical_extent) * 100).div_ceil(scale) as u32).max(1)
}

#[test]
fn table_measured_row_height_increases_at_rendered_wrap_boundary()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let typography = ViewerTypographyConfig {
        preview_font_size: 14,
    };
    let renderer = KucThemeBridge::try_document_host(
        katana_ui_core::theme::ThemeSnapshot::dark(),
        typography,
    )?;
    let appearance = katana_ui_core::render_model::UiGridCellAppearance {
        font_size_px: typography.preview_font_size,
        font_role: "document-body".to_owned(),
        wrap_text: true,
        wrap_mode: katana_ui_core::render_model::UiGridWrapMode::Grapheme,
        ..Default::default()
    };
    let boundary = (2..200)
        .find(|&n| renderer.grid_cell_line_count(&"W".repeat(n), &appearance, 1163) > 1)
        .ok_or("no wrap boundary found")?;
    let row_height = |n: usize| -> Result<f32, Box<dyn std::error::Error>> {
        let path = dir.path().join(format!("boundary-{n}.md"));
        std::fs::write(
            &path,
            format!("| Header |\n| --- |\n| {} |\n", "W".repeat(n)),
        )?;
        let fixture = StorybookFixture {
            label: format!("boundary-{n}"),
            path,
        };
        let scene = PreviewBuilder::default().build_with_typography_and_interaction(
            &fixture,
            ViewerViewport {
                width: 1187.0,
                height: 600.0,
            },
            false,
            ViewerTypographyConfig {
                preview_font_size: 14,
            },
            score_visual_interaction(),
        )?;
        let table = scene
            .targets
            .iter()
            .find(|target| target.source.raw.text.contains("Header"))
            .ok_or("table target missing")?;
        Ok(table.rect.height)
    };
    let before = row_height(boundary - 1)?;
    let after = row_height(boundary)?;
    assert!(
        after > before,
        "wrapped cell must increase the planned table height: {before} -> {after}"
    );
    Ok(())
}
