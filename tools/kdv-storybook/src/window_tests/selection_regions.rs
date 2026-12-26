use super::*;

#[test]
fn storybook_window_selection_copy_includes_viewer_body_text()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample_basic.md"),
        PreviewBuilder::default(),
    );
    let width = 1000;
    let height = 900;
    storybook.update_frame_size(width, height);
    storybook.update_scene(width, height)?;
    storybook.set_text_selection_for_tests((0, 0), (width, height));

    let payload = storybook
        .selected_text_payload_for_tests(width, height)
        .ok_or("selection payload missing")?;

    assert!(
        payload.contains("KatanA Rendering")
            || payload.contains("Basic Markdown")
            || payload.contains("core Markdown rendering"),
        "selection payload must include viewer body text: {payload}"
    );
    Ok(())
}

#[test]
fn storybook_window_selection_copy_includes_loaded_artifact_text()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = temp_markdown_fixture(
        "artifact-selection.md",
        "```mermaid\ngraph TD\n  A[Start] --> B[End]\n```\n",
    )?;
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        FixtureCatalog {
            fixtures: vec![fixture],
        },
        PreviewBuilder::with_diagram_engine(Arc::new(TextDiagramEngine)),
    );
    let width = 1000;
    let height = 900;
    storybook.update_frame_size(width, height);
    storybook.update_scene_loaded(width, height)?;
    storybook.set_text_selection_for_tests((0, 0), (width, height));

    let payload = storybook
        .selected_text_payload_for_tests(width, height)
        .ok_or("selection payload missing")?;

    assert!(
        payload.contains("Artifact Needle"),
        "selection payload must include loaded artifact text extraction: {payload}"
    );
    Ok(())
}

#[test]
fn storybook_window_selection_copy_includes_settings_text() -> Result<(), Box<dyn std::error::Error>>
{
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample_basic.md"),
        PreviewBuilder::default(),
    );
    let width = 1000;
    let height = 900;
    storybook.update_frame_size(width, height);
    storybook.update_scene(width, height)?;
    storybook.set_text_selection_for_tests((0, 0), (width, height));

    let payload = storybook
        .selected_text_payload_for_tests(width, height)
        .ok_or("selection payload missing")?;

    assert!(
        payload.contains("Hover highlight") && payload.contains("Diagram controls"),
        "selection payload must include settings text: {payload}"
    );
    Ok(())
}

#[test]
fn storybook_window_selection_copy_includes_file_tree_text()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample_basic.md"),
        PreviewBuilder::default(),
    );
    let width = 1000;
    let height = 900;
    storybook.update_frame_size(width, height);
    storybook.update_scene(width, height)?;
    storybook.set_text_selection_for_tests((0, 0), (width, height));

    let payload = storybook
        .selected_text_payload_for_tests(width, height)
        .ok_or("selection payload missing")?;

    assert!(
        payload.contains("katana/sample_basic.md"),
        "selection payload must include file tree text: {payload}"
    );
    Ok(())
}

#[test]
fn storybook_window_selection_copy_includes_header_and_status_text()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample_basic.md"),
        PreviewBuilder::default(),
    );
    let width = 1000;
    let height = 900;
    storybook.update_frame_size(width, height);
    storybook.update_scene(width, height)?;
    storybook.set_text_selection_for_tests((0, 0), (width, height));

    let payload = storybook
        .selected_text_payload_for_tests(width, height)
        .ok_or("selection payload missing")?;

    assert!(
        payload.contains("katana/sample_basic.md") && payload.contains("command=none"),
        "selection payload must include header and status text: {payload}"
    );
    Ok(())
}
