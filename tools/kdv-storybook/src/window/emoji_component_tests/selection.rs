use super::*;

#[test]
fn katana_sample_special_characters_multiline_selection_uses_text_flow()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = super::super::StorybookWindow::new(
        StorybookArgs::default(),
        FixtureCatalog {
            fixtures: vec![real_katana_fixture("katana/sample.md")],
        },
        PreviewBuilder::default(),
    );

    storybook.update_scene(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let target = storybook
        .scene
        .as_ref()
        .ok_or("scene missing")?
        .targets
        .iter()
        .find(|target| target.source.raw.text.contains("Emoji: 🦀"))
        .cloned()
        .ok_or("KatanA sample Special Characters emoji target missing")?;
    storybook.scroll_y = (target.rect.y - 120.0).max(0.0);

    let canvas = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    let html = text_run_bounds_containing(&canvas, "HTML entities")
        .ok_or("HTML entities text run missing")?;
    let math = text_run_bounds_containing(&canvas, "Math symbols")
        .ok_or("Math symbols text run missing")?;

    let start = (html.x + html.width / 2, html.y + html.height / 2);
    let end = (math.x + math.width / 3, math.y + math.height / 2);
    storybook.set_text_selection_for_tests(start, end);
    let payload = storybook
        .selected_text_payload_for_tests(WINDOW_WIDTH, WINDOW_HEIGHT)
        .ok_or("selection payload missing")?;

    assert!(
        payload.contains("Japanese: こんにちは世界"),
        "middle Special Characters lines must be selected as text flow, not endpoint x-slices: {payload:?}"
    );
    assert!(
        payload.contains("Emoji:"),
        "middle Special Characters emoji label must remain selectable as a complete visual line: {payload:?}"
    );
    Ok(())
}
