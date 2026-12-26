use super::*;

#[test]
fn selection_screenshot_smoke_writes_requested_output_path() -> Result<(), String> {
    let args = StorybookArgs::parse([
        "--selection-screenshot-smoke".to_string(),
        "--screenshot-output".to_string(),
        "target/example-selection.png".to_string(),
    ])?;

    assert!(args.selection_screenshot_smoke);
    assert_eq!(
        std::path::Path::new("target/example-selection.png"),
        args.screenshot_output
    );
    Ok(())
}

#[test]
fn window_selection_screenshot_smoke_writes_requested_output_path() -> Result<(), String> {
    let args = StorybookArgs::parse([
        "--window-selection-screenshot-smoke".to_string(),
        "--screenshot-output".to_string(),
        "target/example-window-selection.png".to_string(),
    ])?;

    assert!(args.window_selection_screenshot_smoke);
    assert_eq!(
        std::path::Path::new("target/example-window-selection.png"),
        args.screenshot_output
    );
    Ok(())
}

#[test]
fn window_hover_screenshot_smoke_writes_requested_output_path() -> Result<(), String> {
    let args = StorybookArgs::parse([
        "--window-hover-screenshot-smoke".to_string(),
        "--screenshot-output".to_string(),
        "target/example-window-hover.png".to_string(),
    ])?;

    assert!(args.window_hover_screenshot_smoke);
    assert_eq!(
        std::path::Path::new("target/example-window-hover.png"),
        args.screenshot_output
    );
    Ok(())
}

#[test]
fn window_smoke_fixture_can_target_direct_html_margin_review() -> Result<(), String> {
    let args = StorybookArgs::parse([
        "--window-hover-screenshot-smoke".to_string(),
        "--window-smoke-fixture".to_string(),
        "direct/html-alignment.html".to_string(),
        "--screenshot-output".to_string(),
        "target/example-window-html-margin.png".to_string(),
    ])?;

    assert!(args.window_hover_screenshot_smoke);
    assert_eq!("direct/html-alignment.html", args.window_smoke_fixture);
    assert_eq!(
        std::path::Path::new("target/example-window-html-margin.png"),
        args.screenshot_output
    );
    Ok(())
}

#[test]
fn window_footnote_screenshot_smoke_writes_requested_output_path() -> Result<(), String> {
    let args = StorybookArgs::parse([
        "--window-footnote-screenshot-smoke".to_string(),
        "--screenshot-output".to_string(),
        "target/example-window-footnote.png".to_string(),
    ])?;

    assert!(args.window_footnote_screenshot_smoke);
    assert_eq!(
        std::path::Path::new("target/example-window-footnote.png"),
        args.screenshot_output
    );
    Ok(())
}

#[test]
fn window_table_screenshot_smoke_writes_requested_output_path() -> Result<(), String> {
    let args = StorybookArgs::parse([
        "--window-table-screenshot-smoke".to_string(),
        "--screenshot-output".to_string(),
        "target/example-window-table.png".to_string(),
    ])?;

    assert!(args.window_table_screenshot_smoke);
    assert_eq!(
        std::path::Path::new("target/example-window-table.png"),
        args.screenshot_output
    );
    Ok(())
}

#[test]
fn window_code_copy_screenshot_smoke_writes_requested_output_path() -> Result<(), String> {
    let args = StorybookArgs::parse([
        "--window-code-copy-screenshot-smoke".to_string(),
        "--screenshot-output".to_string(),
        "target/example-window-code-copy.png".to_string(),
    ])?;

    assert!(args.window_code_copy_screenshot_smoke);
    assert_eq!(
        std::path::Path::new("target/example-window-code-copy.png"),
        args.screenshot_output
    );
    Ok(())
}
