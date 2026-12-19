use super::{
    Canvas, KucThemeBridge, PreviewBuilder, PreviewCrop, StorybookFixture, StorybookPalette,
    SurfaceArea, UiNode, ViewerTypographyConfig, ViewerViewport, linux_reference_table_gap,
    score_visual_interaction, stable_table_header_fill_starts,
};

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
