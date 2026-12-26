use super::*;

#[test]
fn parsed_output_cache_keeps_multiple_fixture_outputs() -> Result<(), Box<dyn std::error::Error>> {
    let builder = PreviewBuilder::default();
    let first = fixture("direct/sample.md");
    let second = fixture("direct/html-alignment.html");

    builder.build_scene(lazy_request(&first))?;
    builder.build_scene(lazy_request(&second))?;
    builder.build_scene(lazy_request(&first))?;

    let stats = builder.builder_cache_stats()?;
    assert_eq!(2, stats.parsed_misses);
    assert_eq!(1, stats.lazy_scene_hits);
    assert_eq!(2, stats.lazy_scene_misses);
    assert_eq!(0, stats.parsed_hits);
    Ok(())
}

#[test]
fn lazy_scene_cache_keeps_state_specific_scenes() -> Result<(), Box<dyn std::error::Error>> {
    let builder = PreviewBuilder::default();
    let fixture = fixture("direct/sample.md");
    let mut first = lazy_request(&fixture);
    first.interaction.hover_highlight_enabled = true;
    builder.build_scene(first)?;

    let mut changed = lazy_request(&fixture);
    changed.interaction.hover_highlight_enabled = false;
    builder.build_scene(changed)?;

    let mut restored = lazy_request(&fixture);
    restored.interaction.hover_highlight_enabled = true;
    builder.build_scene(restored)?;

    let stats = builder.builder_cache_stats()?;
    assert_eq!(1, stats.lazy_scene_hits);
    assert_eq!(2, stats.lazy_scene_misses);
    Ok(())
}

#[test]
fn lazy_scene_cache_keeps_code_control_specific_scenes() -> Result<(), Box<dyn std::error::Error>> {
    let builder = PreviewBuilder::default();
    let fixture = fixture("direct/sample.md");
    let mut first = lazy_request(&fixture);
    first.interaction.code_controls_enabled = true;
    builder.build_scene(first)?;

    let mut changed = lazy_request(&fixture);
    changed.interaction.code_controls_enabled = false;
    builder.build_scene(changed)?;

    let mut restored = lazy_request(&fixture);
    restored.interaction.code_controls_enabled = true;
    builder.build_scene(restored)?;

    let stats = builder.builder_cache_stats()?;
    assert_eq!(1, stats.lazy_scene_hits);
    assert_eq!(2, stats.lazy_scene_misses);
    Ok(())
}

#[test]
fn lazy_scene_cache_updates_when_table_theme_changes() -> Result<(), Box<dyn std::error::Error>> {
    fn first_grid(
        node: &katana_ui_core::render_model::UiNode,
    ) -> Option<&katana_ui_core::render_model::UiNode> {
        if node.kind() == katana_ui_core::render_model::UiNodeKind::Grid {
            return Some(node);
        }
        node.children().iter().find_map(first_grid)
    }
    let builder = PreviewBuilder::default();
    let fixture = fixture("katana/sample.md");
    let mut first = lazy_request(&fixture);
    let mut theme = katana_document_viewer::KdvThemeSnapshot::katana_dark();
    theme.table_header_background = "#010203".to_owned();
    first.theme = Some(theme.clone());
    builder.build_scene(first)?;

    theme.table_header_background = "#040506".to_owned();
    let mut changed = lazy_request(&fixture);
    changed.theme = Some(theme);
    let scene = builder.build_scene(changed)?;
    assert_eq!(
        Some([4, 5, 6, 255]),
        scene.theme.color("table-header-background")
    );
    let grid = first_grid(scene.tree.root()).ok_or("sample grid missing")?;
    assert_eq!(
        Some("#040506"),
        grid.props().grid.cells[0].appearance.fill_color.as_deref()
    );
    let stats = builder.builder_cache_stats()?;
    assert_eq!(2, stats.lazy_scene_misses);
    Ok(())
}

#[test]
fn lazy_scene_cache_keeps_typography_specific_scenes() -> Result<(), Box<dyn std::error::Error>> {
    let builder = PreviewBuilder::default();
    let fixture = fixture("direct/sample.md");
    builder.build_scene(lazy_request(&fixture))?;

    let mut changed = lazy_request(&fixture);
    changed.typography = ViewerTypographyConfig {
        preview_font_size: 22,
    };
    let scene = builder.build_scene(changed)?;

    assert_eq!(22, scene.typography.preview_font_size);
    assert_eq!(
        Some(22.0),
        scene.theme.font("document-body").map(|font| font.size)
    );
    assert_eq!(
        Some(20.0),
        scene.theme.font("document-code").map(|font| font.size)
    );
    assert_eq!(Some(20.0), scene.theme.font("code").map(|font| font.size));
    let stats = builder.builder_cache_stats()?;
    assert_eq!(2, stats.lazy_scene_misses);
    assert_eq!(0, stats.lazy_scene_hits);
    Ok(())
}
