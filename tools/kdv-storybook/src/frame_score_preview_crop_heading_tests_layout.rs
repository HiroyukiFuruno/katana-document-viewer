use super::{
    KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT, KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH, KucThemeBridge,
    PREVIEW_FONT_SIZE, PreviewBuilder, PreviewCrop, StorybookFixture, UiNode,
    ViewerTypographyConfig, ViewerViewport, score_visual_interaction,
};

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
    // 独立 KatanA の見出し高さは Noto 30.4375、游ゴシック 33.625、ヒラギノ 31.5。
    let title_height = if cfg!(target_os = "linux") {
        31.0
    } else if cfg!(target_os = "windows") {
        34.0
    } else {
        32.0
    };
    assert_eq!(title_height, heading.rect.height);
    let hovered = scene
        .tree
        .with_hover_surface_for_node_id(Some(&heading.node_id.0.as_str().into()));
    let hits = KucThemeBridge::document_host_with_typography(
        scene.theme.clone(),
        scene.document_typography,
    )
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
