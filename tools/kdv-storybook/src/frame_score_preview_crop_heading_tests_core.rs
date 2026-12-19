#[cfg(target_os = "linux")]
use super::linux_reference_table_gap;
use super::{
    KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT, KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH, PREVIEW_FONT_SIZE,
    PreviewBuilder, PreviewCrop, StorybookFixture, UiNode, ViewerTypographyConfig, ViewerViewport,
    score_visual_interaction,
};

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
        // Linux 独立参照では 5.3 の文字上端から表まで 38px。
        // ヒット領域は文字より上に始まり、表の上端は見出しの後ろに来る。
        let heading_to_grid = single_table.rect.y - single_heading.rect.y;
        assert!(
            (38.0..=46.0).contains(&heading_to_grid),
            "Linux heading-to-grid distance: {heading_to_grid}"
        );
        linux_reference_table_gap()?
    };
    #[cfg(target_os = "windows")]
    let reference_gap = super::yugothic::reference_table_gap()?;
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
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
